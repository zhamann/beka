use rusqlite::{Connection, OptionalExtension, Row, params_from_iter};
use serde_json::{Value, json};

use super::schedule::{Frequency, near};
use crate::dates::Date;
use crate::error::{Error, Result};
use crate::money::{self, dollars};

pub const SHOWN: &str =
    "(card_id IS NULL OR card_id IN (SELECT id FROM accounts WHERE archived = 0))";

pub struct Payment {
    pub id: i64,
    pub merchant: String,
    pub name: String,
    pub frequency: Frequency,
    pub near_only: bool,
    pub reference_cents: Option<i64>,
    pub average: bool,
    pub manual_cents: Option<i64>,
    pub anchor: Option<Date>,
    pub category_id: Option<i64>,
    pub account_id: Option<i64>,
    pub card_id: Option<i64>,
    pub status: String,
    pub checked: Option<Date>,
}

impl Payment {
    pub fn matches(&self, merchant: &str, amount_cents: i64) -> bool {
        self.card_id.is_none()
            && self.merchant.to_lowercase() == merchant.to_lowercase()
            && (!self.near_only
                || self
                    .reference_cents
                    .is_none_or(|reference| near(amount_cents, reference)))
    }

    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        let date = |text: Option<String>| text.as_deref().and_then(Date::parse);
        Ok(Self {
            id: row.get("id")?,
            merchant: row.get("merchant")?,
            name: row.get("name")?,
            frequency: Frequency::parse(&row.get::<_, String>("frequency")?)
                .unwrap_or(Frequency::Monthly),
            near_only: row.get::<_, String>("match_mode")? == "near",
            reference_cents: row.get("reference_amount_cents")?,
            average: row.get::<_, String>("amount_mode")? == "average",
            manual_cents: row.get("manual_amount_cents")?,
            anchor: date(row.get("anchor_date")?),
            category_id: row.get("category_id")?,
            account_id: row.get("account_id")?,
            card_id: row.get("card_id")?,
            status: row.get("status")?,
            checked: date(row.get("checked_at")?),
        })
    }
}

pub fn load(conn: &Connection, filter: &str, values: &[&str]) -> Result<Vec<Payment>> {
    let mut statement = conn.prepare(&format!(
        "SELECT * FROM recurring WHERE {filter} ORDER BY name COLLATE NOCASE, id"
    ))?;
    let payments = statement
        .query_map(params_from_iter(values), Payment::from_row)?
        .collect::<rusqlite::Result<_>>()?;
    Ok(payments)
}

pub fn one(conn: &Connection, id: i64) -> Result<Payment> {
    let id = id.to_string();
    load(conn, "id = ?1", &[&id])?
        .pop()
        .ok_or_else(|| Error::failed(format!("There's no recurring payment {id}.")))
}

pub fn resolve(conn: &Connection, given: &str) -> Result<Payment> {
    let given = given.trim();
    if let Ok(id) = given.parse::<i64>() {
        return one(conn, id);
    }
    for column in ["name", "merchant"] {
        let mut found = load(conn, &format!("{column} = ?1 COLLATE NOCASE"), &[given])?;
        match found.len() {
            0 => continue,
            1 => return Ok(found.remove(0)),
            _ => {
                return Err(Error::failed(format!(
                    "More than one recurring payment has the {column} \"{given}\"; give its id instead."
                )));
            }
        }
    }
    Err(Error::failed(format!(
        "There's no recurring payment named \"{given}\". List them with beka recurring --status all."
    )))
}

pub struct Standing {
    pub last_charge: Option<Date>,
    pub next_charge: Option<Date>,
    pub overdue: bool,
    pub amount_cents: i64,
    pub monthly_cents: i64,
    pub charges: usize,
    pub category: Option<String>,
    pub account: Option<String>,
}

struct Charge {
    date: Date,
    amount_cents: i64,
    account: String,
    category: String,
}

fn charges(conn: &Connection, id: i64) -> Result<Vec<Charge>> {
    let mut statement = conn.prepare(
        "SELECT t.date, -t.amount_cents, a.name, c.name FROM transactions t
         JOIN accounts a ON a.id = t.account_id JOIN categories c ON c.id = t.category_id
         WHERE t.recurring_id = ?1 ORDER BY t.date DESC, t.id DESC",
    )?;
    let rows = statement
        .query_map([id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<(String, i64, String, String)>>>()?;
    Ok(rows
        .into_iter()
        .filter_map(|(date, amount_cents, account, category)| {
            Some(Charge {
                date: Date::parse(&date)?,
                amount_cents,
                account,
                category,
            })
        })
        .collect())
}

pub fn standing(conn: &Connection, payment: &Payment, on: Date) -> Result<Standing> {
    let linked = charges(conn, payment.id)?;
    let latest = linked.first();
    let last_charge = latest.map(|charge| charge.date);
    let year_ago = on.add_months(-12);
    let recent: Vec<i64> = linked
        .iter()
        .filter(|charge| charge.date > year_ago)
        .map(|charge| charge.amount_cents)
        .collect();
    let fallback = payment
        .manual_cents
        .or(payment.reference_cents)
        .unwrap_or(0);
    let amount_cents = match latest {
        Some(_) if payment.card_id.is_some() => fallback,
        Some(_) if payment.average && !recent.is_empty() => {
            money::share(recent.iter().sum(), recent.len() as i64)
        }
        Some(latest) => latest.amount_cents,
        None => fallback,
    };
    let active = payment.status == "active";
    let quiet_since = last_charge.max(payment.checked);
    let overdue = active
        && last_charge.is_some()
        && quiet_since.is_some_and(|since| payment.frequency.overdue(since, on));
    Ok(Standing {
        last_charge,
        next_charge: active
            .then(|| {
                payment
                    .frequency
                    .next_charge(last_charge, payment.anchor, on)
            })
            .flatten(),
        overdue,
        amount_cents,
        monthly_cents: payment.frequency.monthly(amount_cents),
        charges: linked.len(),
        category: match latest {
            Some(charge) => Some(charge.category.clone()),
            None => name_of(conn, "categories", payment.category_id)?,
        },
        account: match latest {
            Some(charge) => Some(charge.account.clone()),
            None => name_of(conn, "accounts", payment.account_id)?,
        },
    })
}

fn name_of(conn: &Connection, table: &str, id: Option<i64>) -> Result<Option<String>> {
    let Some(id) = id else {
        return Ok(None);
    };
    Ok(conn
        .query_row(
            &format!("SELECT name FROM {table} WHERE id = ?1"),
            [id],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn describe(conn: &Connection, payment: &Payment, on: Date) -> Result<Value> {
    let standing = standing(conn, payment, on)?;
    let text = |date: Option<Date>| date.map(|date| date.to_string());
    Ok(json!({
        "id": payment.id,
        "name": payment.name,
        "merchant": payment.merchant,
        "status": payment.status,
        "frequency": payment.frequency.name(),
        "match_mode": if payment.near_only { "near" } else { "any" },
        "reference_amount": payment.reference_cents.map(dollars),
        "amount_mode": if payment.average { "average" } else { "latest" },
        "anchor_date": text(payment.anchor),
        "card": name_of(conn, "accounts", payment.card_id)?,
        "category": standing.category,
        "account": standing.account,
        "amount": dollars(standing.amount_cents),
        "monthly": dollars(standing.monthly_cents),
        "charges": standing.charges,
        "last_charge": text(standing.last_charge),
        "next_charge": text(standing.next_charge),
        "overdue": standing.overdue,
    }))
}
