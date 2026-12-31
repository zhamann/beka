use jiff::civil::Date;
use rusqlite::{Connection, Params, Row};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::schedule::{Frequency, near};
use crate::dates::add_months;
use crate::db;
use crate::error::{Error, Result};
use crate::money::{as_dollars, dollars, share};

pub const SHOWN: &str =
    "(card_id IS NULL OR card_id IN (SELECT id FROM accounts WHERE archived = 0))";

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Active,
    Ended,
    Dismissed,
}

#[derive(Clone, Copy)]
pub enum Rule {
    Any,
    Near(i64),
    CardFee { card_id: i64 },
}

impl Rule {
    pub fn covers(self, amount_cents: i64) -> bool {
        match self {
            Self::Any => true,
            Self::Near(reference_cents) => near(amount_cents, reference_cents),
            Self::CardFee { .. } => false,
        }
    }

    pub fn match_mode(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::Near(_) | Self::CardFee { .. } => "near",
        }
    }
}

pub struct Payment {
    pub id: i64,
    pub merchant: String,
    pub name: String,
    pub status: Status,
    pub frequency: Frequency,
    pub rule: Rule,
    reference_cents: Option<i64>,
    manual_cents: Option<i64>,
    average: bool,
    anchor: Option<Date>,
    checked: Option<Date>,
    category: Option<String>,
    account: Option<String>,
    card: Option<String>,
}

impl Payment {
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        let reference_cents = row.get("reference_amount_cents")?;
        let near_only = row.get::<_, String>("match_mode")? == "near";
        Ok(Self {
            id: row.get("id")?,
            merchant: row.get("merchant")?,
            name: row.get("name")?,
            status: db::named(row, "status")?,
            frequency: db::named(row, "frequency")?,
            rule: match (row.get("card_id")?, reference_cents) {
                (Some(card_id), _) => Rule::CardFee { card_id },
                (None, Some(cents)) if near_only => Rule::Near(cents),
                (None, _) => Rule::Any,
            },
            reference_cents,
            manual_cents: row.get("manual_amount_cents")?,
            average: row.get::<_, String>("amount_mode")? == "average",
            anchor: row.get("anchor_date")?,
            checked: row.get("checked_at")?,
            category: row.get("category")?,
            account: row.get("account")?,
            card: row.get("card")?,
        })
    }
}

pub fn load(conn: &Connection, filter: &str, params: impl Params) -> Result<Vec<Payment>> {
    let sql = format!(
        "SELECT *, (SELECT name FROM categories WHERE id = category_id) AS category,
           (SELECT name FROM accounts WHERE id = account_id) AS account,
           (SELECT name FROM accounts WHERE id = card_id) AS card
         FROM recurring WHERE {filter} ORDER BY name COLLATE NOCASE, id"
    );
    Ok(db::rows(conn, &sql, params, Payment::from_row)?)
}

pub fn one(conn: &Connection, id: i64) -> Result<Payment> {
    load(conn, "id = ?1", [id])?
        .pop()
        .ok_or_else(|| Error::failed(format!("There's no recurring payment {id}.")))
}

pub fn resolve(conn: &Connection, given: &str) -> Result<Payment> {
    let given = given.trim();
    if let Ok(id) = given.parse::<i64>() {
        return one(conn, id);
    }
    for column in ["name", "merchant"] {
        let mut found = load(conn, &format!("{column} = ?1 COLLATE NOCASE"), [given])?;
        if found.len() > 1 {
            return Err(Error::failed(format!(
                "More than one recurring payment has the {column} \"{given}\"; give its id instead."
            )));
        }
        if let Some(payment) = found.pop() {
            return Ok(payment);
        }
    }
    Err(Error::failed(format!(
        "There's no recurring payment named \"{given}\". List them with beka recurring --status all."
    )))
}

#[derive(Serialize)]
pub struct Standing {
    pub id: i64,
    pub name: String,
    merchant: String,
    status: Status,
    pub frequency: Frequency,
    match_mode: &'static str,
    reference_amount: Value,
    amount_mode: &'static str,
    anchor_date: Option<Date>,
    pub card: Option<String>,
    pub category: Option<String>,
    pub account: Option<String>,
    #[serde(serialize_with = "as_dollars")]
    pub amount: i64,
    #[serde(serialize_with = "as_dollars")]
    pub monthly: i64,
    charges: usize,
    pub last_charge: Option<Date>,
    pub next_charge: Option<Date>,
    pub overdue: bool,
}

struct Charge {
    date: Date,
    amount_cents: i64,
    account: String,
    category: String,
}

fn usual_amount(payment: &Payment, charges: &[Charge], on: Date) -> i64 {
    let year_ago = add_months(on, -12);
    let past_year: Vec<i64> = charges
        .iter()
        .filter(|charge| charge.date > year_ago)
        .map(|charge| charge.amount_cents)
        .collect();
    match (charges.first(), payment.rule) {
        (Some(_), Rule::Any | Rule::Near(_)) if payment.average && !past_year.is_empty() => {
            share(past_year.iter().sum(), past_year.len() as i64)
        }
        (Some(latest), Rule::Any | Rule::Near(_)) => latest.amount_cents,
        (None, _) | (_, Rule::CardFee { .. }) => payment
            .manual_cents
            .or(payment.reference_cents)
            .unwrap_or(0),
    }
}

pub fn standing(conn: &Connection, payment: Payment, on: Date) -> Result<Standing> {
    let charges = db::rows(
        conn,
        "SELECT t.date, -t.amount_cents, a.name, c.name FROM transactions t
         JOIN accounts a ON a.id = t.account_id JOIN categories c ON c.id = t.category_id
         WHERE t.recurring_id = ?1 ORDER BY t.date DESC, t.id DESC",
        [payment.id],
        |row| {
            Ok(Charge {
                date: row.get(0)?,
                amount_cents: row.get(1)?,
                account: row.get(2)?,
                category: row.get(3)?,
            })
        },
    )?;
    let amount = usual_amount(&payment, &charges, on);
    let count = charges.len();
    let latest = charges.into_iter().next();
    let last_charge = latest.as_ref().map(|charge| charge.date);
    let (category, account) = match latest {
        Some(charge) => (Some(charge.category), Some(charge.account)),
        None => (payment.category, payment.account),
    };
    let active = payment.status == Status::Active;
    let frequency = payment.frequency;
    Ok(Standing {
        id: payment.id,
        name: payment.name,
        merchant: payment.merchant,
        status: payment.status,
        frequency,
        match_mode: payment.rule.match_mode(),
        reference_amount: payment.reference_cents.map_or(Value::Null, dollars),
        amount_mode: if payment.average { "average" } else { "latest" },
        anchor_date: payment.anchor,
        card: payment.card,
        category,
        account,
        amount,
        monthly: frequency.monthly(amount),
        charges: count,
        last_charge,
        next_charge: active
            .then(|| frequency.next_charge(last_charge, payment.anchor, on))
            .flatten(),
        overdue: active
            && last_charge.is_some_and(|last| {
                frequency.overdue(payment.checked.map_or(last, |day| day.max(last)), on)
            }),
    })
}
