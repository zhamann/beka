use jiff::civil::Date;
use rusqlite::Connection;
use serde::Serialize;
use serde_json::{Value, json};

use super::rows::COLUMNS;
use crate::command::{Context, Input};
use crate::db;
use crate::error::Result;

const COLUMN_RULES: [&str; 6] = [
    "When the transaction posted, as YYYY-MM-DD (M/D/YYYY is read too).",
    "A short, clean name for who was paid or who paid, like \"Walmart\" or \"Club Fitness\". Use the same spelling every time; reuse the merchant names below.",
    "The original text from the bank, unchanged.",
    "Negative for money out (purchases, payments, transfers out), positive for money in (refunds, paychecks, transfers in). No currency symbol needed. Flip the sign if the bank shows purchases as positive.",
    "Exactly one of the categories below.",
    "Exactly one of the account names below, for the account the transaction is on.",
];

const RULES: [&str; 7] = [
    "The first row names the columns. Quote any value that contains a comma.",
    "One purchase can be split across categories as several rows with the same date, merchant and description.",
    "Moving money between the household's own accounts gets an excluded category (like Internal Transfers) on both sides.",
    "Paying a credit card gets an excluded category (like Credit Card Payment) on both the bank account and the card.",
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

fn categories(conn: &Connection) -> rusqlite::Result<Vec<Value>> {
    db::rows(
        conn,
        "SELECT name, type FROM categories ORDER BY name COLLATE NOCASE",
        [],
        |row| {
            let (name, kind) = <(String, String)>::try_from(row)?;
            Ok(json!({ "name": name, "meaning": type_meaning(&kind), "type": kind }))
        },
    )
}

fn accounts(conn: &Connection) -> rusqlite::Result<Vec<Value>> {
    db::rows(
        conn,
        "SELECT name, kind FROM accounts WHERE archived = 0 ORDER BY name COLLATE NOCASE",
        [],
        |row| {
            let (name, kind) = <(String, String)>::try_from(row)?;
            Ok(json!({ "name": name, "kind": kind }))
        },
    )
}

#[derive(Serialize)]
struct Use {
    #[serde(skip)]
    merchant: String,
    name: String,
    uses: i64,
    last_used: Date,
}

fn history(used: &[Use]) -> Option<Value> {
    let most_common = used.first()?;
    let latest = used
        .iter()
        .rev()
        .max_by_key(|category| category.last_used)?;
    let mut history = json!({ "merchant": most_common.merchant, "categories": used });
    if latest.name != most_common.name {
        history["latest"] = json!(latest.name);
    }
    Some(history)
}

fn merchants(conn: &Connection) -> rusqlite::Result<Vec<Value>> {
    let used = db::rows(
        conn,
        "SELECT t.merchant, c.name, count(*) AS uses, max(t.date) AS last_used
         FROM transactions t JOIN categories c ON c.id = t.category_id
         GROUP BY t.merchant COLLATE NOCASE, c.id
         ORDER BY t.merchant COLLATE NOCASE, uses DESC, last_used DESC",
        [],
        |row| {
            Ok(Use {
                merchant: row.get(0)?,
                name: row.get(1)?,
                uses: row.get(2)?,
                last_used: row.get(3)?,
            })
        },
    )?;
    Ok(used
        .chunk_by(|a, b| a.merchant.to_lowercase() == b.merchant.to_lowercase())
        .filter_map(history)
        .collect())
}

pub fn guide(context: &Context, _input: &Input) -> Result<Value> {
    let conn = context.conn;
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
