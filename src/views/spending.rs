use std::cmp::Reverse;
use std::collections::BTreeMap;

use rusqlite::Connection;
use serde_json::{Map, Value, json};

use crate::command::{Context, Input};
use crate::dates::Month;
use crate::error::Result;
use crate::money::{dollars, share};
use crate::on::{self, Months};
use crate::records::{refs, tables};

#[derive(Clone, Copy, Default)]
struct Spent {
    total: i64,
    recurring: i64,
}

impl Spent {
    fn add(&mut self, other: Self) {
        self.total += other.total;
        self.recurring += other.recurring;
    }

    fn shown(self) -> Value {
        json!({ "total": dollars(self.total), "recurring": dollars(self.recurring) })
    }
}

struct Category {
    name: String,
    by_month: BTreeMap<String, Spent>,
}

impl Category {
    fn spent(&self, month: Month) -> Spent {
        self.by_month
            .get(&month.to_string())
            .copied()
            .unwrap_or_default()
    }

    fn average(&self, months: &Months) -> Spent {
        let complete = months.complete();
        let sum = |pick: fn(Spent) -> i64| {
            let total = complete.iter().map(|month| pick(self.spent(*month))).sum();
            share(total, complete.len() as i64)
        };
        Spent {
            total: sum(|spent| spent.total),
            recurring: sum(|spent| spent.recurring),
        }
    }

    fn shown(&self, months: &Months) -> Value {
        let by_month: Map<String, Value> = months
            .shown
            .iter()
            .map(|month| (month.to_string(), self.spent(*month).shown()))
            .collect();
        json!({
            "name": self.name,
            "by_month": by_month,
            "average": self.average(months).shown(),
        })
    }
}

fn categories(conn: &Connection, months: &Months, only: Option<i64>) -> Result<Vec<Category>> {
    let (Some(first), Some(last)) = (months.shown.first(), months.shown.last()) else {
        return Ok(Vec::new());
    };
    let mut statement = conn.prepare(
        "SELECT c.id, c.name, substr(t.date, 1, 7) AS month, -sum(t.amount_cents),
           -sum(CASE WHEN t.recurring_id IS NULL THEN 0 ELSE t.amount_cents END)
         FROM categories c LEFT JOIN transactions t
           ON t.category_id = c.id AND t.date BETWEEN ?1 AND ?2
         WHERE c.type = 'spending' AND (?3 IS NULL OR c.id = ?3)
         GROUP BY c.id, month ORDER BY c.id",
    )?;
    let rows = statement
        .query_map(
            (first.first.to_string(), last.last().to_string(), only),
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<i64>>(3)?.unwrap_or(0),
                    row.get::<_, Option<i64>>(4)?.unwrap_or(0),
                ))
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut found: Vec<(i64, Category)> = Vec::new();
    for (id, name, month, total, recurring) in rows {
        if found.last().is_none_or(|(last, _)| *last != id) {
            found.push((
                id,
                Category {
                    name,
                    by_month: BTreeMap::new(),
                },
            ));
        }
        if let (Some(month), Some((_, category))) = (month, found.last_mut()) {
            category.by_month.insert(month, Spent { total, recurring });
        }
    }
    Ok(found.into_iter().map(|(_, category)| category).collect())
}

pub fn spending(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let on = on::day(context, input);
    let months = on::months(input, on)?;
    let only = input
        .text("category")
        .map(|given| refs::resolve(conn, &tables::CATEGORIES, given))
        .transpose()?;
    let mut shown: Vec<Category> = categories(conn, &months, only)?
        .into_iter()
        .filter(|category| {
            only.is_some()
                || months
                    .shown
                    .iter()
                    .any(|month| category.spent(*month).total != 0)
        })
        .collect();
    shown.sort_by_cached_key(|category| {
        (
            Reverse(category.average(&months).total),
            category.name.to_lowercase(),
        )
    });
    let mut totals = Category {
        name: String::new(),
        by_month: BTreeMap::new(),
    };
    for category in &shown {
        for (month, spent) in &category.by_month {
            totals
                .by_month
                .entry(month.clone())
                .or_default()
                .add(*spent);
        }
    }
    let mut totals_shown = totals.shown(&months);
    Ok(json!({
        "on": on.to_string(),
        "months": months.shown.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "current_month": months.current.map(|month| month.to_string()),
        "categories": shown.iter().map(|category| category.shown(&months)).collect::<Vec<_>>(),
        "totals": { "by_month": totals_shown["by_month"].take(), "average": totals_shown["average"].take() },
    }))
}
