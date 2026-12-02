use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value, json};

use super::rows::{self, Row};
use crate::command::{Change, Input};
use crate::error::{Error, Result};
use crate::money::dollars;
use crate::on;
use crate::recurring::{detect, link};

fn key(account_id: i64, date: &str, amount_cents: i64, description: &str) -> String {
    format!(
        "{account_id}|{date}|{amount_cents}|{}",
        description.trim().to_lowercase()
    )
}

pub fn duplicates(conn: &Connection, rows: &[Row]) -> Result<Vec<bool>> {
    let (Some(first), Some(last)) = (
        rows.iter().map(|row| &row.date).min(),
        rows.iter().map(|row| &row.date).max(),
    ) else {
        return Ok(Vec::new());
    };
    let mut statement = conn.prepare(
        "SELECT account_id, date, amount_cents, description FROM transactions
         WHERE date BETWEEN ?1 AND ?2",
    )?;
    let mut stored: HashMap<String, usize> = HashMap::new();
    let found = statement.query_map([first, last], |row| {
        Ok(key(
            row.get(0)?,
            &row.get::<_, String>(1)?,
            row.get(2)?,
            &row.get::<_, String>(3)?,
        ))
    })?;
    for found in found {
        *stored.entry(found?).or_default() += 1;
    }
    Ok(rows
        .iter()
        .map(|row| {
            let key = key(
                row.account_id,
                &row.date,
                row.amount_cents,
                &row.description,
            );
            match stored.get_mut(&key) {
                Some(left) if *left > 0 => {
                    *left -= 1;
                    true
                }
                _ => false,
            }
        })
        .collect())
}

fn usual_categories(conn: &Connection) -> Result<HashMap<String, String>> {
    let mut statement = conn.prepare(
        "SELECT merchant, name FROM (
           SELECT t.merchant, c.name, t.date,
             row_number() OVER (PARTITION BY lower(t.merchant) ORDER BY t.date DESC, t.id DESC) AS n
           FROM transactions t JOIN categories c ON c.id = t.category_id
         ) WHERE n <= 10
         GROUP BY lower(merchant), name ORDER BY lower(merchant), count(*) DESC, max(date) DESC",
    )?;
    let mut usual = HashMap::new();
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (merchant, category) = row?;
        usual.entry(merchant.to_lowercase()).or_insert(category);
    }
    Ok(usual)
}

fn same_charge(conn: &Connection, row: &Row) -> Result<bool> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM transactions WHERE account_id = ?1 AND date = ?2 AND amount_cents = ?3
             AND lower(merchant) = lower(?4) LIMIT 1",
            (row.account_id, &row.date, row.amount_cents, &row.merchant),
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

fn brief(row: &Row) -> Value {
    json!({
        "line": row.line,
        "date": row.date,
        "account": row.account,
        "merchant": row.merchant,
        "description": row.description,
        "amount": dollars(row.amount_cents),
        "category": row.category,
    })
}

struct Batch {
    account_id: i64,
    account: String,
    added: i64,
    skipped: i64,
}

fn batches(rows: &[Row], skipped: &[bool]) -> Vec<Batch> {
    let mut batches: Vec<Batch> = Vec::new();
    for (row, skip) in rows.iter().zip(skipped) {
        let index = match batches
            .iter()
            .position(|batch| batch.account_id == row.account_id)
        {
            Some(index) => index,
            None => {
                batches.push(Batch {
                    account_id: row.account_id,
                    account: row.account.clone(),
                    added: 0,
                    skipped: 0,
                });
                batches.len() - 1
            }
        };
        if *skip {
            batches[index].skipped += 1;
        } else {
            batches[index].added += 1;
        }
    }
    batches.retain(|batch| batch.added > 0);
    batches
}

fn file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn import(change: &Change, input: &Input) -> Result<Value> {
    let conn = change.conn;
    let path = input.text("csv").unwrap_or_default();
    let text = std::fs::read_to_string(path)
        .map_err(|error| Error::failed(format!("Couldn't read {path}: {error}.")))?;
    let on = match input.text("on") {
        Some(text) => on::parse(text)?,
        None => on::parse(change.today)?,
    };
    let rows = rows::read(conn, &text)?;
    let skipped = duplicates(conn, &rows)?;
    let usual = usual_categories(conn)?;
    let mut possible_duplicates = Vec::new();
    let mut unusual_categories = Vec::new();
    for (row, skip) in rows.iter().zip(&skipped) {
        if *skip {
            continue;
        }
        if same_charge(conn, row)? {
            possible_duplicates.push(brief(row));
        }
        if let Some(usual) = usual.get(&row.merchant.to_lowercase())
            && *usual != row.category
        {
            let mut shown = brief(row);
            shown["usual_category"] = Value::String(usual.clone());
            unusual_categories.push(shown);
        }
    }
    let mut imports = Vec::new();
    for batch in batches(&rows, &skipped) {
        conn.execute(
            "INSERT INTO imports (imported_at, account_id, file_name, added, skipped)
             VALUES (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?1, ?2, ?3, ?4)",
            (
                batch.account_id,
                file_name(path),
                batch.added,
                batch.skipped,
            ),
        )?;
        let import_id = conn.last_insert_rowid();
        let mut insert = conn.prepare(
            "INSERT INTO transactions (date, account_id, merchant, description, amount_cents,
               category_id, import_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )?;
        for (row, _) in rows
            .iter()
            .zip(&skipped)
            .filter(|(row, skip)| !**skip && row.account_id == batch.account_id)
        {
            insert.execute((
                &row.date,
                row.account_id,
                &row.merchant,
                &row.description,
                row.amount_cents,
                row.category_id,
                import_id,
            ))?;
        }
        imports.push(json!({
            "id": import_id,
            "account": batch.account,
            "added": batch.added,
            "skipped": batch.skipped,
        }));
    }
    let linked = link::link_all(conn)?;
    let candidates = detect::candidates(conn, on)?;
    let skipped_rows: Vec<Value> = rows
        .iter()
        .zip(&skipped)
        .filter(|(_, skip)| **skip)
        .map(|(row, _)| brief(row))
        .collect();
    Ok(json!({
        "added": rows.len() - skipped_rows.len(),
        "skipped": skipped_rows.len(),
        "imports": imports,
        "skipped_duplicates": skipped_rows,
        "possible_duplicates": possible_duplicates,
        "unusual_categories": unusual_categories,
        "linked_to_recurring": linked,
        "recurring_candidates": candidates.iter().map(detect::Candidate::describe).collect::<Vec<_>>(),
    }))
}

const SUMMARY: &str =
    "SELECT i.id, i.imported_at, a.name AS account, i.file_name, i.added, i.skipped,
       count(t.id) AS remaining, min(t.date) AS first_date, max(t.date) AS last_date
     FROM imports i JOIN accounts a ON a.id = i.account_id
     LEFT JOIN transactions t ON t.import_id = i.id";

fn summary(row: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": row.get::<_, i64>(0)?,
        "imported_at": row.get::<_, String>(1)?,
        "account": row.get::<_, String>(2)?,
        "file_name": row.get::<_, String>(3)?,
        "added": row.get::<_, i64>(4)?,
        "skipped": row.get::<_, i64>(5)?,
        "remaining": row.get::<_, i64>(6)?,
        "first_date": row.get::<_, Option<String>>(7)?,
        "last_date": row.get::<_, Option<String>>(8)?,
    }))
}

pub fn list(conn: &Connection, _input: &Input) -> Result<Value> {
    let mut statement = conn.prepare(&format!("{SUMMARY} GROUP BY i.id ORDER BY i.id DESC"))?;
    let found = statement
        .query_map([], summary)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Value::Array(found))
}

pub fn undo(change: &Change, input: &Input) -> Result<Value> {
    let conn = change.conn;
    let id = input
        .integer("id")
        .ok_or_else(|| Error::usage("Say which import by its id; beka import list shows them."))?;
    let record = conn
        .query_row(
            &format!("{SUMMARY} WHERE i.id = ?1 GROUP BY i.id"),
            [id],
            summary,
        )
        .optional()?
        .ok_or_else(|| {
            Error::failed(format!(
                "There's no import {id}. beka import list shows them."
            ))
        })?;
    conn.execute("DELETE FROM imports WHERE id = ?1", [id])?;
    Ok(json!({ "undone": record, "deleted_transactions": record["remaining"] }))
}
