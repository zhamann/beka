use std::collections::BTreeMap;

use jiff::civil::Date;
use serde::Serialize;

use crate::command::{Context, Input};
use crate::dates::Month;
use crate::db;
use crate::error::Result;
use crate::money::{as_dollars, share};
use crate::on::Months;

#[derive(Clone, Copy, Serialize)]
pub struct Flow {
    #[serde(serialize_with = "as_dollars")]
    pub income: i64,
    #[serde(serialize_with = "as_dollars")]
    pub recurring: i64,
    #[serde(serialize_with = "as_dollars")]
    pub spending: i64,
    #[serde(serialize_with = "as_dollars")]
    pub left_over: i64,
}

impl Flow {
    fn new(income: i64, recurring: i64, spending: i64) -> Self {
        Self {
            income,
            recurring,
            spending,
            left_over: income - recurring - spending,
        }
    }
}

#[derive(Serialize)]
pub struct MonthFlow {
    pub month: Month,
    pub complete: bool,
    #[serde(flatten)]
    pub flow: Flow,
}

#[derive(Serialize)]
pub struct Average {
    pub months: usize,
    #[serde(flatten)]
    pub flow: Flow,
}

#[derive(Serialize)]
pub struct Overview {
    pub on: Date,
    pub months: Vec<MonthFlow>,
    pub average: Average,
}

pub fn overview(context: &Context, input: &Input) -> Result<Overview> {
    let shown = Months::read(context, input)?;
    let flows: BTreeMap<Month, Flow> = db::rows(
        context.conn,
        "SELECT substr(t.date, 1, 7),
           sum(CASE WHEN c.type = 'income' THEN t.amount_cents ELSE 0 END),
           -sum(CASE WHEN c.type = 'spending' AND t.recurring_id IS NOT NULL THEN t.amount_cents ELSE 0 END),
           -sum(CASE WHEN c.type = 'spending' AND t.recurring_id IS NULL THEN t.amount_cents ELSE 0 END)
         FROM transactions t JOIN categories c ON c.id = t.category_id
         WHERE t.date BETWEEN ?1 AND ?2 GROUP BY 1",
        shown.range(),
        |row| {
            Ok((
                row.get(0)?,
                Flow::new(row.get(1)?, row.get(2)?, row.get(3)?),
            ))
        },
    )?
    .into_iter()
    .collect();
    let months: Vec<MonthFlow> = shown
        .shown()
        .map(|month| MonthFlow {
            month,
            complete: shown.is_complete(month),
            flow: flows.get(&month).copied().unwrap_or(Flow::new(0, 0, 0)),
        })
        .collect();
    let complete: Vec<Flow> = months
        .iter()
        .filter(|month| month.complete)
        .map(|month| month.flow)
        .collect();
    let average =
        |pick: fn(&Flow) -> i64| share(complete.iter().map(pick).sum(), complete.len() as i64);
    let flow = Flow::new(
        average(|flow| flow.income),
        average(|flow| flow.recurring),
        average(|flow| flow.spending),
    );
    Ok(Overview {
        on: shown.on,
        average: Average {
            months: complete.len(),
            flow,
        },
        months,
    })
}
