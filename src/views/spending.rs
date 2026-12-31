use std::cmp::Reverse;
use std::collections::BTreeMap;

use jiff::civil::Date;
use serde::Serialize;

use crate::command::{Context, Input};
use crate::dates::Month;
use crate::db;
use crate::error::Result;
use crate::money::{as_dollars, share};
use crate::on::Months;
use crate::records::{refs, tables};

#[derive(Clone, Copy, Default, Serialize)]
pub struct Spent {
    #[serde(serialize_with = "as_dollars")]
    pub total: i64,
    #[serde(serialize_with = "as_dollars")]
    pub recurring: i64,
}

#[derive(Serialize)]
pub struct Spread {
    pub by_month: BTreeMap<Month, Spent>,
    pub average: Spent,
}

impl Spread {
    fn new(months: &Months, spent: impl Fn(Month) -> Spent) -> Self {
        let by_month = months.shown().map(|month| (month, spent(month))).collect();
        let complete: Vec<Spent> = months.complete().map(spent).collect();
        let average =
            |pick: fn(&Spent) -> i64| share(complete.iter().map(pick).sum(), complete.len() as i64);
        Self {
            by_month,
            average: Spent {
                total: average(|spent| spent.total),
                recurring: average(|spent| spent.recurring),
            },
        }
    }
}

#[derive(Serialize)]
pub struct Category {
    pub name: String,
    #[serde(flatten)]
    pub spread: Spread,
}

#[derive(Serialize)]
pub struct Spending {
    pub on: Date,
    pub months: Vec<Month>,
    pub current_month: Option<Month>,
    pub categories: Vec<Category>,
    pub totals: Spread,
}

pub fn spending(context: &Context, input: &Input) -> Result<Spending> {
    let conn = context.conn;
    let months = Months::read(context, input)?;
    let only = input
        .text("category")
        .map(|given| refs::resolve(conn, &tables::CATEGORIES, given))
        .transpose()?;
    let (from, to) = months.range();
    let found: Vec<(String, Option<Month>, Spent)> = db::rows(
        conn,
        "SELECT c.name, substr(t.date, 1, 7) AS month, coalesce(-sum(t.amount_cents), 0),
           -sum(CASE WHEN t.recurring_id IS NULL THEN 0 ELSE t.amount_cents END)
         FROM categories c LEFT JOIN transactions t
           ON t.category_id = c.id AND t.date BETWEEN ?1 AND ?2
         WHERE c.type = 'spending' AND (?3 IS NULL OR c.id = ?3)
         GROUP BY c.id, month",
        (from, to, only),
        |row| {
            let spent = Spent {
                total: row.get(2)?,
                recurring: row.get(3)?,
            };
            Ok((row.get(0)?, row.get(1)?, spent))
        },
    )?;
    let mut by_name: BTreeMap<String, BTreeMap<Month, Spent>> = BTreeMap::new();
    for (name, month, spent) in found {
        let by_month = by_name.entry(name).or_default();
        by_month.extend(month.map(|month| (month, spent)));
    }
    by_name.retain(|_, by_month| only.is_some() || by_month.values().any(|spent| spent.total != 0));
    let mut categories: Vec<Category> = by_name
        .iter()
        .map(|(name, by_month)| Category {
            name: name.clone(),
            spread: Spread::new(&months, |month| {
                by_month.get(&month).copied().unwrap_or_default()
            }),
        })
        .collect();
    categories.sort_by_cached_key(|category| {
        (
            Reverse(category.spread.average.total),
            category.name.to_lowercase(),
        )
    });
    let totals = Spread::new(&months, |month| {
        let spent = by_name.values().filter_map(|by_month| by_month.get(&month));
        Spent {
            total: spent.clone().map(|spent| spent.total).sum(),
            recurring: spent.map(|spent| spent.recurring).sum(),
        }
    });
    Ok(Spending {
        on: months.on,
        months: months.shown().collect(),
        current_month: months.current(),
        categories,
        totals,
    })
}
