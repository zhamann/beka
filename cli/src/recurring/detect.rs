use rusqlite::Connection;
use serde_json::{Value, json};

use super::payments::{self, Payment};
use super::schedule::{Frequency, median, near};
use crate::dates::{Date, days_between};
use crate::error::Result;
use crate::money::dollars;

#[derive(Clone)]
struct Charge {
    merchant: String,
    date: Date,
    amount_cents: i64,
}

pub struct Candidate {
    pub merchant: String,
    pub frequency: Frequency,
    pub near_only: bool,
    pub reference_cents: i64,
    pub last_date: Date,
    pub count: usize,
}

impl Candidate {
    pub fn describe(&self) -> Value {
        json!({
            "merchant": self.merchant,
            "frequency": self.frequency.name(),
            "match_mode": if self.near_only { "near" } else { "any" },
            "amount": dollars(self.reference_cents),
            "last_date": self.last_date.to_string(),
            "count": self.count,
        })
    }
}

fn gaps(dates: &[Date]) -> Vec<i64> {
    dates
        .windows(2)
        .map(|pair| days_between(pair[0], pair[1]))
        .collect()
}

pub fn frequency_of(dates: &[Date]) -> Option<Frequency> {
    let mut sorted = dates.to_vec();
    sorted.sort_unstable();
    if sorted.len() < 2 {
        return None;
    }
    let gaps = gaps(&sorted);
    Frequency::ALL.into_iter().find(|frequency| {
        let minimum = if frequency.is_rare() { 2 } else { 3 };
        let fitting = gaps.iter().filter(|gap| frequency.fits(**gap)).count();
        sorted.len() >= minimum && fitting * 4 >= gaps.len() * 3
    })
}

fn cluster_by_amount(charges: &[Charge]) -> Vec<Vec<Charge>> {
    let mut sorted = charges.to_vec();
    sorted.sort_by_key(|charge| charge.amount_cents);
    let mut clusters: Vec<Vec<Charge>> = Vec::new();
    for charge in sorted {
        match clusters.last_mut() {
            Some(cluster) if near(charge.amount_cents, median(&amounts(cluster))) => {
                cluster.push(charge);
            }
            _ => clusters.push(vec![charge]),
        }
    }
    clusters
}

fn amounts(charges: &[Charge]) -> Vec<i64> {
    charges.iter().map(|charge| charge.amount_cents).collect()
}

fn dates(charges: &[Charge]) -> Vec<Date> {
    charges.iter().map(|charge| charge.date).collect()
}

fn unlinked_spending(conn: &Connection) -> Result<Vec<Vec<Charge>>> {
    let mut statement = conn.prepare(
        "SELECT t.merchant, t.date, -t.amount_cents FROM transactions t
         JOIN categories c ON c.id = t.category_id
         WHERE t.amount_cents < 0 AND c.type = 'spending' AND t.recurring_id IS NULL
           AND t.not_recurring = 0
         ORDER BY t.date, t.id",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<(String, String, i64)>>>()?;
    let mut merchants: Vec<(String, Vec<Charge>)> = Vec::new();
    for (merchant, date, amount_cents) in rows {
        let Some(date) = Date::parse(&date) else {
            continue;
        };
        let key = merchant.to_lowercase();
        let charge = Charge {
            merchant,
            date,
            amount_cents,
        };
        match merchants.iter_mut().find(|(name, _)| *name == key) {
            Some((_, charges)) => charges.push(charge),
            None => merchants.push((key, vec![charge])),
        }
    }
    Ok(merchants.into_iter().map(|(_, charges)| charges).collect())
}

struct Group {
    charges: Vec<Charge>,
    near_only: bool,
    frequency: Option<Frequency>,
}

fn groups(charges: &[Charge]) -> Vec<Group> {
    let all_dates = dates(charges);
    if let Some(frequency) = frequency_of(&all_dates)
        && gaps(&all_dates)
            .iter()
            .all(|gap| frequency.at_least_half(*gap))
    {
        return vec![Group {
            charges: charges.to_vec(),
            near_only: false,
            frequency: Some(frequency),
        }];
    }
    cluster_by_amount(charges)
        .into_iter()
        .map(|cluster| Group {
            frequency: frequency_of(&dates(&cluster)),
            charges: cluster,
            near_only: true,
        })
        .collect()
}

pub fn candidates(conn: &Connection, on: Date) -> Result<Vec<Candidate>> {
    let known = payments::load(conn, "card_id IS NULL", &[])?;
    let mut found = Vec::new();
    for charges in unlinked_spending(conn)? {
        let covered = |reference: i64| {
            known
                .iter()
                .any(|payment: &Payment| covers(payment, &charges[0].merchant, reference))
        };
        for group in groups(&charges) {
            let Some(frequency) = group.frequency else {
                continue;
            };
            let few = group.charges.len() * 5 < charges.len() * 3;
            if frequency.is_rare() && group.near_only && few {
                continue;
            }
            let reference_cents = median(&amounts(&group.charges));
            let Some(last_date) = group.charges.iter().map(|charge| charge.date).max() else {
                continue;
            };
            if covered(reference_cents) || frequency.overdue(last_date, on) {
                continue;
            }
            found.push(Candidate {
                merchant: group.charges[0].merchant.clone(),
                frequency,
                near_only: group.near_only,
                reference_cents,
                last_date,
                count: group.charges.len(),
            });
        }
    }
    found.sort_by(|a, b| {
        (a.merchant.to_lowercase(), a.reference_cents)
            .cmp(&(b.merchant.to_lowercase(), b.reference_cents))
    });
    Ok(found)
}

fn covers(payment: &Payment, merchant: &str, reference: i64) -> bool {
    payment.merchant.to_lowercase() == merchant.to_lowercase()
        && (!payment.near_only
            || payment
                .reference_cents
                .is_some_and(|known| near(reference, known)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dates(texts: &[&str]) -> Vec<Date> {
        texts
            .iter()
            .map(|text| Date::parse(text).unwrap())
            .collect()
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
            assert_eq!(frequency_of(&dates(given)), frequency, "{given:?}");
        }
    }
}
