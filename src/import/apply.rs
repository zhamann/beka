use std::collections::HashMap;
use std::path::Path;

use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value, json};

use super::rows::{self, Row};
use crate::command::{Context, Input};
use crate::error::{Error, Result};
use crate::recurring::{detect, link};
use crate::{db, on};

type Charge = (i64, Date, i64, String);

fn charge(row: &Row) -> Charge {
    let description = row.description.to_lowercase();
    (row.account_id, row.date, row.amount, description)
}

struct Sorted {
    fresh: Vec<Row>,
    stored: Vec<Row>,
}

fn sort_out_stored(conn: &Connection, rows: Vec<Row>) -> Result<Sorted> {
    let first = rows.iter().map(|row| row.date).min();
    let last = rows.iter().map(|row| row.date).max();
    let mut left: HashMap<Charge, usize> = HashMap::new();
    for (account_id, date, amount, description) in db::rows(
        conn,
        "SELECT account_id, date, amount_cents, description FROM transactions
         WHERE date BETWEEN ?1 AND ?2",
        (first, last),
        |row| <(i64, Date, i64, String)>::try_from(row),
    )? {
        let description = description.trim().to_lowercase();
        *left
            .entry((account_id, date, amount, description))
            .or_default() += 1;
    }
    let (stored, fresh) = rows
        .into_iter()
        .partition(|row| match left.get_mut(&charge(row)) {
            Some(count) if *count > 0 => {
                *count -= 1;
                true
            }
            _ => false,
        });
    Ok(Sorted { fresh, stored })
}

fn usual_categories(conn: &Connection) -> Result<HashMap<String, String>> {
    let mut usual = HashMap::new();
    for (merchant, category) in db::rows(
        conn,
        "SELECT merchant, name FROM (
           SELECT t.merchant, c.name, t.date,
             row_number() OVER (PARTITION BY lower(t.merchant) ORDER BY t.date DESC, t.id DESC) AS n
           FROM transactions t JOIN categories c ON c.id = t.category_id
         ) WHERE n <= 10
         GROUP BY lower(merchant), name ORDER BY lower(merchant), count(*) DESC, max(date) DESC",
        [],
        |row| <(String, String)>::try_from(row),
    )? {
        usual.entry(merchant.to_lowercase()).or_insert(category);
    }
    Ok(usual)
}

fn unusual_categories(conn: &Connection, rows: &[Row]) -> Result<Vec<Value>> {
    let usual = usual_categories(conn)?;
    Ok(rows
        .iter()
        .filter_map(|row| {
            let usual = usual
                .get(&row.merchant.to_lowercase())
                .filter(|usual| **usual != row.category)?;
            let mut shown = json!(row);
            shown["usual_category"] = json!(usual);
            Some(shown)
        })
        .collect())
}

fn possible_duplicates<'a>(conn: &Connection, rows: &'a [Row]) -> Result<Vec<&'a Row>> {
    let mut found = Vec::new();
    for row in rows {
        let same_charge: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM transactions WHERE account_id = ?1 AND date = ?2
               AND amount_cents = ?3 AND lower(merchant) = lower(?4))",
            (row.account_id, row.date, row.amount, &row.merchant),
            |row| row.get(0),
        )?;
        if same_charge {
            found.push(row);
        }
    }
    Ok(found)
}

struct Batch<'a> {
    account_id: i64,
    account: &'a str,
    rows: Vec<&'a Row>,
    skipped: usize,
}

fn store(conn: &Connection, file_name: &str, batch: &Batch) -> Result<Value> {
    conn.execute(
        "INSERT INTO imports (imported_at, account_id, file_name, added, skipped)
         VALUES (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?1, ?2, ?3, ?4)",
        (batch.account_id, file_name, batch.rows.len(), batch.skipped),
    )?;
    let import_id = conn.last_insert_rowid();
    let mut insert = conn.prepare(
        "INSERT INTO transactions (date, account_id, merchant, description, amount_cents,
           category_id, import_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    for row in &batch.rows {
        insert.execute((
            row.date,
            row.account_id,
            &row.merchant,
            &row.description,
            row.amount,
            row.category_id,
            import_id,
        ))?;
    }
    Ok(json!({
        "id": import_id,
        "account": batch.account,
        "added": batch.rows.len(),
        "skipped": batch.skipped,
    }))
}

pub fn import(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let path = input.text("csv").unwrap_or_default();
    let text = std::fs::read_to_string(path)
        .map_err(|error| Error::failed(format!("Couldn't read {path}: {error}.")))?;
    let file_name = Path::new(path).file_name().unwrap_or_default();
    let rows = rows::read(conn, &text)?;
    let mut accounts: Vec<(i64, String)> = Vec::new();
    for row in &rows {
        if accounts.iter().all(|(id, _)| *id != row.account_id) {
            accounts.push((row.account_id, row.account.clone()));
        }
    }
    let Sorted { fresh, stored } = sort_out_stored(conn, rows)?;
    let possible_duplicates = json!(possible_duplicates(conn, &fresh)?);
    let unusual_categories = unusual_categories(conn, &fresh)?;
    let mut imports = Vec::new();
    for (account_id, account) in &accounts {
        let of_account = |row: &&Row| row.account_id == *account_id;
        let batch = Batch {
            account_id: *account_id,
            account,
            rows: fresh.iter().filter(of_account).collect(),
            skipped: stored.iter().filter(of_account).count(),
        };
        if !batch.rows.is_empty() {
            imports.push(store(conn, &file_name.to_string_lossy(), &batch)?);
        }
    }
    Ok(json!({
        "added": fresh.len(),
        "skipped": stored.len(),
        "imports": imports,
        "skipped_duplicates": stored,
        "possible_duplicates": possible_duplicates,
        "unusual_categories": unusual_categories,
        "linked_to_recurring": link::link_all(conn)?,
        "recurring_candidates": detect::candidates(conn, on::day(context, input))?,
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

pub fn list(context: &Context, _input: &Input) -> Result<Value> {
    let sql = format!("{SUMMARY} GROUP BY i.id ORDER BY i.id DESC");
    Ok(Value::Array(db::rows(context.conn, &sql, [], summary)?))
}

pub fn undo(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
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
