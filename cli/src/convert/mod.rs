mod accounts;
mod jobs;
mod ledger;
mod pay;
mod prose;
mod report;
mod source;
mod target;
mod terms;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde_json::Value;

use crate::command::{Command, Field, Handler, Input, Kind};
use crate::error::{Error, Result};
use crate::{activity, db};
use report::Report;

pub const KEPT_KINDS: &str = "('checking', 'savings', 'credit_card', 'loan')";

pub fn command() -> Command {
    Command::new(
        "convert",
        "Convert the web app's database (schema version 9) into a new Beka database. It reads the old file without changing it, never overwrites, and moves every field the new schema drops into details text or notes. It prints counts, never row contents.",
        Handler::Files(run),
    )
    .keywords(&[
        "convert", "migrate", "migration", "web", "app", "old", "legacy", "upgrade", "switch",
    ])
    .field(Field::positional(
        "old",
        Kind::Text,
        "The web app's database file, read without changing it.",
    ))
    .field(
        Field::flag(
            "to",
            Kind::Text,
            "Where to write the new database. Nothing may exist there yet.",
        )
        .required(),
    )
}

fn run(input: &Input) -> Result<Value> {
    let old = PathBuf::from(input.text("old").unwrap_or_default());
    let to = PathBuf::from(input.text("to").unwrap_or_default());
    convert(&old, &to, input.switch("dry-run"))
}

pub fn convert(old: &Path, to: &Path, dry_run: bool) -> Result<Value> {
    let work = target::workspace(to)?;
    let snapshot = work.path().join("old.db");
    source::snapshot(old, &snapshot)?;
    let built = work.path().join("new.db");
    let mut summary = build(old, &snapshot, &built)?;
    if !dry_run {
        target::place(&built, to)?;
    }
    summary["database"] = Value::String(to.display().to_string());
    summary["dry_run"] = Value::Bool(dry_run);
    Ok(summary)
}

fn build(old: &Path, snapshot: &Path, built: &Path) -> Result<Value> {
    let mut conn = db::create(built)?;
    source::attach(&conn, snapshot, old)?;
    let tx = conn.transaction()?;
    activity::remove_triggers(&tx)?;
    let mut report = Report::default();
    accounts::refuse_cut_accounts_in_use(&tx)?;
    accounts::members(&tx, &mut report)?;
    ledger::categories(&tx, &mut report)?;
    accounts::accounts(&tx, &mut report)?;
    ledger::recurring(&tx)?;
    ledger::imports(&tx, &mut report)?;
    ledger::transactions(&tx, &mut report)?;
    jobs::jobs(&tx, &mut report)?;
    jobs::other_income(&tx, &mut report)?;
    report.dropped(&tx)?;
    activity::install_triggers(&tx)?;
    let counts = report::counts(&tx)?;
    tx.execute(
        "INSERT INTO main.activity (at, table_name, row_id, action, after)
         VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'database', 0, 'insert',
           json_object('converted_from', 'the web app''s database, schema version 9', 'counts', json(?1)))",
        [counts.to_string()],
    )?;
    tx.commit()?;
    conn.execute_batch("DETACH DATABASE old;")?;
    conn.close().map_err(|(_, error)| Error::from(error))?;
    Ok(report.finish(counts))
}

fn count(conn: &Connection, sql: &str) -> Result<usize> {
    let count: i64 = conn.query_row(sql, [], |row| row.get(0))?;
    Ok(usize::try_from(count).unwrap_or(0))
}

fn note(conn: &Connection, topic: &str, text: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO main.notes (topic, text) VALUES (?1, ?2)",
        (topic, text),
    )?;
    Ok(())
}
