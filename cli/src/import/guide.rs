use rusqlite::Connection;
use serde_json::{Value, json};

use super::rows::COLUMNS;
use crate::command::Input;
use crate::error::Result;

const COLUMN_RULES: [&str; 6] = [
    "When the transaction posted, as YYYY-MM-DD (M/D/YYYY is read too).",
    "A short, clean name for who was paid or who paid, like \"Walmart\" or \"Club Fitness\". Use the same spelling every time; reuse the merchant names below.",
    "The original text from the bank, unchanged.",
    "Negative for money out (purchases, payments, transfers out), positive for money in (refunds, paychecks, transfers in). No currency symbol needed. Flip the sign if the bank shows purchases as positive.",
    "Exactly one of the categories below.",
    "Exactly one of the account names below, for the account the transaction is on.",
];

const RULES: [&str; 8] = [
    "The first row names the columns. Quote any value that contains a comma.",
    "One purchase can be split across categories as several rows with the same date, merchant and description.",
    "Moving money between the household's own accounts gets an excluded category (like Internal Transfers) on both sides.",
    "Paying a credit card gets an excluded category (like Credit Card Payment) on both the bank account and the card.",
    "When a job's paystubs are recorded in Beka, give its paycheck deposits an excluded category, since overview already counts the paystub's net pay as income.",
    "If you can't tell what a transaction was for, use Uncategorized rather than guessing.",
    "Follow the history below: use the category a merchant usually gets. When a merchant's latest category differs from its most common one, the household changed its mind; use the latest.",
    "Rows already stored with the same account, date, amount and description are skipped, so overlapping exports are safe. Run beka import <csv> --dry-run first to see what would happen.",
];

fn type_meaning(kind: &str) -> &'static str {
    match kind {
        "income" => "Money coming in, like paychecks and interest.",
        "excluded" => "Left out of everything: transfers, card payments, investing.",
        _ => "Counted in spending.",
    }
}

fn categories(conn: &Connection) -> Result<Vec<Value>> {
    let mut statement =
        conn.prepare("SELECT name, type FROM categories ORDER BY name COLLATE NOCASE")?;
    let rows = statement
        .query_map([], |row| {
            let kind: String = row.get(1)?;
            Ok(json!({
                "name": row.get::<_, String>(0)?,
                "type": kind,
                "meaning": type_meaning(&kind),
            }))
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

fn accounts(conn: &Connection) -> Result<Vec<Value>> {
    let mut statement = conn.prepare(
        "SELECT name, kind FROM accounts WHERE archived = 0 ORDER BY name COLLATE NOCASE",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok(json!({ "name": row.get::<_, String>(0)?, "kind": row.get::<_, String>(1)? }))
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

struct Use {
    category: String,
    uses: i64,
    last_used: String,
}

impl Use {
    fn shown(&self) -> Value {
        json!({ "name": self.category, "uses": self.uses, "last_used": self.last_used })
    }
}

fn history(merchant: String, used: &[Use]) -> Value {
    let latest = used.iter().fold(&used[0], |latest, next| {
        if next.last_used > latest.last_used {
            next
        } else {
            latest
        }
    });
    let mut history = json!({
        "merchant": merchant,
        "categories": used.iter().map(Use::shown).collect::<Vec<_>>(),
    });
    if latest.category != used[0].category {
        history["latest"] = Value::String(latest.category.clone());
    }
    history
}

fn merchants(conn: &Connection) -> Result<Vec<Value>> {
    let mut statement = conn.prepare(
        "SELECT t.merchant, c.name, count(*) AS uses, max(t.date) AS last_used
         FROM transactions t JOIN categories c ON c.id = t.category_id
         GROUP BY t.merchant COLLATE NOCASE, c.id
         ORDER BY t.merchant COLLATE NOCASE, uses DESC, last_used DESC",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                Use {
                    category: row.get(1)?,
                    uses: row.get(2)?,
                    last_used: row.get(3)?,
                },
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut histories: Vec<(String, Vec<Use>)> = Vec::new();
    for (merchant, used) in rows {
        match histories.last_mut() {
            Some((name, all)) if name.to_lowercase() == merchant.to_lowercase() => all.push(used),
            _ => histories.push((merchant, vec![used])),
        }
    }
    Ok(histories
        .into_iter()
        .map(|(merchant, used)| history(merchant, &used))
        .collect())
}

pub fn guide(conn: &Connection, _input: &Input) -> Result<Value> {
    let columns: Vec<Value> = COLUMNS
        .iter()
        .zip(COLUMN_RULES)
        .map(|(name, rule)| json!({ "name": name, "rule": rule }))
        .collect();
    Ok(json!({
        "purpose": "Convert bank and credit card exports into one CSV file that beka import reads.",
        "header": COLUMNS.join(","),
        "columns": columns,
        "rules": RULES,
        "categories": categories(conn)?,
        "accounts": accounts(conn)?,
        "merchants": merchants(conn)?,
    }))
}
