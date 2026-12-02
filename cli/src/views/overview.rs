use std::collections::HashMap;

use rusqlite::Connection;
use serde_json::{Value, json};

use crate::command::Input;
use crate::dates::Month;
use crate::error::Result;
use crate::money::{dollars, share};
use crate::on::{self, Months};

#[derive(Clone, Copy, Default)]
struct Flow {
    income: i64,
    recurring: i64,
    spending: i64,
}

impl Flow {
    fn left_over(self) -> i64 {
        self.income - self.recurring - self.spending
    }

    fn shown(self) -> Value {
        json!({
            "income": dollars(self.income),
            "recurring": dollars(self.recurring),
            "spending": dollars(self.spending),
            "left_over": dollars(self.left_over()),
        })
    }
}

const FLOWS: &str = "
  SELECT substr(t.date, 1, 7),
    sum(CASE WHEN c.type = 'income' THEN t.amount_cents ELSE 0 END),
    -sum(CASE WHEN c.type = 'spending' AND t.recurring_id IS NOT NULL THEN t.amount_cents ELSE 0 END),
    -sum(CASE WHEN c.type = 'spending' AND t.recurring_id IS NULL THEN t.amount_cents ELSE 0 END)
    FROM transactions t JOIN categories c ON c.id = t.category_id
    WHERE t.date BETWEEN ?1 AND ?2 GROUP BY 1";

fn flows(conn: &Connection, months: &Months) -> Result<HashMap<String, Flow>> {
    let (Some(first), Some(last)) = (months.shown.first(), months.shown.last()) else {
        return Ok(HashMap::new());
    };
    let mut statement = conn.prepare(FLOWS)?;
    let rows = statement.query_map(
        (first.first().to_string(), last.last().to_string()),
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                Flow {
                    income: row.get(1)?,
                    recurring: row.get(2)?,
                    spending: row.get(3)?,
                },
            ))
        },
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn average(flows: &HashMap<String, Flow>, complete: &[Month]) -> Flow {
    let count = complete.len() as i64;
    let sum = |pick: fn(Flow) -> i64| {
        let total = complete
            .iter()
            .map(|month| flows.get(&month.to_string()).copied().map_or(0, pick))
            .sum();
        share(total, count)
    };
    Flow {
        income: sum(|flow| flow.income),
        recurring: sum(|flow| flow.recurring),
        spending: sum(|flow| flow.spending),
    }
}

pub fn overview(conn: &Connection, input: &Input) -> Result<Value> {
    let on = on::day(conn, input)?;
    let months = on::months(input, on)?;
    let flows = flows(conn, &months)?;
    let by_month: Vec<Value> = months
        .shown
        .iter()
        .map(|month| {
            let mut shown = flows
                .get(&month.to_string())
                .copied()
                .unwrap_or_default()
                .shown();
            shown["month"] = json!(month.to_string());
            shown["complete"] = json!(Some(*month) != months.current);
            shown
        })
        .collect();
    let complete = months.complete();
    let mut averaged = average(&flows, &complete).shown();
    averaged["months"] = json!(complete.len());
    Ok(json!({
        "on": on.to_string(),
        "months": by_month,
        "average": averaged,
    }))
}
