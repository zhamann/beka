use jiff::civil::Date;
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::command::{Context, Input};
use crate::dates::Month;
use crate::error::Result;
use crate::on;
use crate::recurring::payments::{self, Standing};

fn transactions(conn: &Connection, on: Date) -> Result<Option<Value>> {
    let latest: Option<Date> =
        conn.query_row("SELECT max(date) FROM transactions", [], |row| row.get(0))?;
    let last_month = Month::of(on).shift(-1);
    let message = match latest {
        None => "No transactions are imported yet.".to_string(),
        Some(latest) if Month::of(latest) < last_month => {
            format!("{}'s transactions aren't imported yet.", last_month.name())
        }
        Some(_) => return Ok(None),
    };
    Ok(Some(json!({
        "kind": "transactions",
        "message": message,
        "latest": latest.map(|latest| latest.to_string()),
        "fix": "beka import <csv>",
    })))
}

fn uncategorized(conn: &Connection) -> Result<Option<Value>> {
    let count: i64 = conn.query_row(
        "SELECT count(*) FROM transactions t JOIN categories c ON c.id = t.category_id
         WHERE c.builtin = 1",
        [],
        |row| row.get(0),
    )?;
    Ok((count > 0).then(|| {
        json!({
            "kind": "uncategorized",
            "message": if count == 1 {
                "1 transaction is uncategorized.".to_string()
            } else {
                format!("{count} transactions are uncategorized.")
            },
            "count": count,
            "fix": "beka transactions list --category Uncategorized, then beka recategorize",
        })
    }))
}

fn overdue(conn: &Connection, on: Date) -> Result<Vec<Value>> {
    let active = format!("{} AND status = 'active'", payments::SHOWN);
    let mut found = Vec::new();
    for payment in payments::load(conn, &active, [])? {
        let standing = payments::standing(conn, payment, on)?;
        if let (true, Some(last)) = (standing.overdue, standing.last_charge) {
            let Standing { id, name, .. } = standing;
            found.push(json!({
                "kind": "recurring-overdue",
                "message": format!("{name} hasn't charged since {last}. Did it end?"),
                "payment": name,
                "last_charge": last,
                "fix": format!("beka recurring set-status {id} ended, or active if it's still charging"),
            }));
        }
    }
    Ok(found)
}

pub fn status(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let on = on::day(context, input);
    let mut reminders: Vec<Value> = Vec::new();
    reminders.extend(transactions(conn, on)?);
    reminders.extend(uncategorized(conn)?);
    reminders.extend(overdue(conn, on)?);
    Ok(json!({ "on": on.to_string(), "reminders": reminders }))
}
