use std::collections::BTreeMap;

use jiff::civil::Date;
use rusqlite::Connection;
use serde::Serialize;

use super::payments::{self, Rule};
use super::schedule::{Frequency, median, near};
use crate::dates::days_between;
use crate::db;
use crate::error::Result;
use crate::money::as_dollars;

struct Charge {
    merchant: String,
    date: Date,
    amount_cents: i64,
}

#[derive(Serialize)]
pub struct Candidate {
    merchant: String,
    frequency: Frequency,
    match_mode: &'static str,
    #[serde(serialize_with = "as_dollars")]
    amount: i64,
    last_date: Date,
    count: usize,
}

fn gaps(charges: &[&Charge]) -> Vec<i64> {
    let mut dates: Vec<Date> = charges.iter().map(|charge| charge.date).collect();
    dates.sort_unstable();
    dates
        .windows(2)
        .map(|pair| days_between(pair[0], pair[1]))
        .collect()
}

fn frequency_of(gaps: &[i64]) -> Option<Frequency> {
    Frequency::ALL.into_iter().find(|frequency| {
        let minimum = if frequency.is_rare() { 1 } else { 2 };
        let fitting = gaps.iter().filter(|gap| frequency.fits(**gap)).count();
        gaps.len() >= minimum && fitting * 4 >= gaps.len() * 3
    })
}

fn median_amount(charges: &[&Charge]) -> i64 {
    let amounts: Vec<i64> = charges.iter().map(|charge| charge.amount_cents).collect();
    median(&amounts)
}

fn cluster_by_amount<'a>(charges: &[&'a Charge]) -> Vec<Vec<&'a Charge>> {
    let mut sorted = charges.to_vec();
    sorted.sort_by_key(|charge| charge.amount_cents);
    let mut clusters: Vec<Vec<&Charge>> = Vec::new();
    for charge in sorted {
        match clusters.last_mut() {
            Some(cluster) if near(charge.amount_cents, median_amount(cluster)) => {
                cluster.push(charge);
            }
            _ => clusters.push(vec![charge]),
        }
    }
    clusters
}

fn candidate(
    charges: &[&Charge],
    frequency: Frequency,
    rule: fn(i64) -> Rule,
) -> Option<Candidate> {
    let amount = median_amount(charges);
    Some(Candidate {
        merchant: charges.first()?.merchant.clone(),
        frequency,
        match_mode: rule(amount).match_mode(),
        amount,
        last_date: charges.iter().map(|charge| charge.date).max()?,
        count: charges.len(),
    })
}

fn repeating(charges: &[&Charge]) -> Vec<Candidate> {
    let gaps_between_all = gaps(charges);
    if let Some(frequency) = frequency_of(&gaps_between_all)
        && gaps_between_all
            .iter()
            .all(|gap| frequency.at_least_half(*gap))
    {
        return candidate(charges, frequency, |_| Rule::Any)
            .into_iter()
            .collect();
    }
    cluster_by_amount(charges)
        .iter()
        .filter_map(|cluster| {
            let frequency = frequency_of(&gaps(cluster))?;
            let few = cluster.len() * 5 < charges.len() * 3;
            if frequency.is_rare() && few {
                return None;
            }
            candidate(cluster, frequency, Rule::Near)
        })
        .collect()
}

pub fn candidates(conn: &Connection, on: Date) -> Result<Vec<Candidate>> {
    let known = payments::load(conn, "card_id IS NULL", [])?;
    let charges = db::rows(
        conn,
        "SELECT t.merchant, t.date, -t.amount_cents FROM transactions t
         JOIN categories c ON c.id = t.category_id
         WHERE t.amount_cents < 0 AND c.type = 'spending' AND t.recurring_id IS NULL
           AND t.not_recurring = 0
         ORDER BY t.date, t.id",
        [],
        |row| {
            Ok(Charge {
                merchant: row.get(0)?,
                date: row.get(1)?,
                amount_cents: row.get(2)?,
            })
        },
    )?;
    let mut merchants: BTreeMap<String, Vec<&Charge>> = BTreeMap::new();
    for charge in &charges {
        merchants
            .entry(charge.merchant.to_lowercase())
            .or_default()
            .push(charge);
    }
    let mut found = Vec::new();
    for (merchant, charges) in merchants {
        found.extend(repeating(&charges).into_iter().filter(|candidate| {
            let covered = known.iter().any(|payment| {
                payment.merchant.to_lowercase() == merchant && payment.rule.covers(candidate.amount)
            });
            !covered && !candidate.frequency.overdue(candidate.last_date, on)
        }));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn charge(date: &str) -> Charge {
        Charge {
            merchant: "Netflix".to_string(),
            date: date.parse().unwrap(),
            amount_cents: 1549,
        }
    }

    #[test]
    fn finds_the_first_frequency_most_gaps_fit() {
        let cases: [(&[&str], Option<Frequency>); 5] = [
            (
                &["2026-01-03", "2026-02-02", "2026-03-04"],
                Some(Frequency::Monthly),
            ),
            (&["2026-01-03", "2026-02-02"], None),
            (&["2025-03-01", "2026-03-04"], Some(Frequency::Yearly)),
            (
                &[
                    "2026-01-01",
                    "2026-01-08",
                    "2026-01-15",
                    "2026-01-22",
                    "2026-03-08",
                ],
                Some(Frequency::Weekly),
            ),
            (&["2026-01-01", "2026-01-20", "2026-03-01"], None),
        ];
        for (given, frequency) in cases {
            let charges: Vec<Charge> = given.iter().map(|date| charge(date)).collect();
            let gaps = gaps(&charges.iter().collect::<Vec<_>>());
            assert_eq!(frequency_of(&gaps), frequency, "{given:?}");
        }
    }
}
