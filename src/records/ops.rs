use rusqlite::types::Value as Sql;
use rusqlite::{Connection, OptionalExtension, params_from_iter};
use serde_json::Value;

use super::{Table, dependents, refs, tables};
use crate::command::{Context, Field, Given, Input, Kind, Need};
use crate::constraint;
use crate::error::{Error, Result};
use crate::present;

pub const DEFAULT_LIMIT: i64 = 100;

pub fn add(table: &Table, context: &Context, input: &Input) -> Result<Value> {
    let mut names = Vec::new();
    let mut values = Vec::new();
    for field in table.fields {
        let given = match (input.get(field.name), field.need) {
            (Some(given), _) => given.clone(),
            (None, Need::Default(default)) => Given::Text(default.to_string()),
            (None, Need::Optional | Need::Required | Need::Positional) => continue,
        };
        names.push(format!("\"{}\"", field.column()));
        values.push(sql_value(context.conn, field, &given)?);
    }
    let placeholders = vec!["?"; values.len()].join(", ");
    let id: i64 = context.conn.query_row(
        &format!(
            "INSERT INTO {} ({}) VALUES ({placeholders}) RETURNING id",
            table.name,
            names.join(", ")
        ),
        params_from_iter(values),
        |row| row.get(0),
    )?;
    finish_write(table, context, id)
}

pub fn set(table: &Table, context: &Context, input: &Input) -> Result<Value> {
    let id = target(table, context.conn, input)?;
    let mut assignments = Vec::new();
    let mut values = Vec::new();
    for field in table.fields {
        if let Some(given) = input.get(field.name) {
            assignments.push(format!("\"{}\" = ?", field.column()));
            values.push(sql_value(context.conn, field, given)?);
        }
    }
    if let Some(paragraph) = input.text("append-details") {
        if input.get("details").is_some() {
            return Err(Error::usage(
                "Use --details to replace the details or --append-details to add to them, not both.",
            ));
        }
        assignments.push(
            "details = CASE WHEN details = '' THEN ? ELSE details || char(10) || char(10) || ? END"
                .to_string(),
        );
        let paragraph = Sql::Text(paragraph.trim().to_string());
        values.extend([paragraph.clone(), paragraph]);
    }
    if assignments.is_empty() {
        return Err(Error::usage(format!(
            "Give at least one field to change on the {}.",
            table.singular
        )));
    }
    if table.name == tables::NOTES.name {
        assignments.push("updated = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')".to_string());
    }
    values.push(Sql::Integer(id));
    context.conn.execute(
        &format!(
            "UPDATE {} SET {} WHERE id = ?",
            table.name,
            assignments.join(", ")
        ),
        params_from_iter(values),
    )?;
    finish_write(table, context, id)
}

pub fn remove(table: &Table, context: &Context, input: &Input) -> Result<Value> {
    let id = target(table, context.conn, input)?;
    let record = get(table, context.conn, id)?;
    let deleted = context
        .conn
        .execute(&format!("DELETE FROM {} WHERE id = ?1", table.name), [id]);
    match deleted {
        Ok(_) => Ok(serde_json::json!({ "deleted": record })),
        Err(error) if constraint::is_foreign_key(&error) => Err(Error::failed(
            dependents::describe(context.conn, table, id)?,
        )),
        Err(error) => Err(error.into()),
    }
}

pub fn show(table: &Table, context: &Context, input: &Input) -> Result<Value> {
    let id = target(table, context.conn, input)?;
    get(table, context.conn, id)
}

pub fn get(table: &Table, conn: &Connection, id: i64) -> Result<Value> {
    conn.query_row(
        &format!("SELECT * FROM {} WHERE id = ?1", table.name),
        [id],
        present::raw_row,
    )
    .optional()?
    .map(present::record)
    .ok_or_else(|| Error::failed(format!("There's no {} {id}.", table.singular)))
}

pub fn list(table: &Table, context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let mut conditions = Vec::new();
    let mut values = Vec::new();
    for field in table.fields {
        let Some(given) = input.get(field.name) else {
            continue;
        };
        let name = field.column();
        match (field.kind, given) {
            (_, Given::Clear) => conditions.push(format!("\"{name}\" IS NULL")),
            (Kind::Text, Given::Text(text)) => {
                conditions.push(format!("instr(lower(\"{name}\"), lower(?)) > 0"));
                values.push(Sql::Text(text.clone()));
            }
            _ => {
                conditions.push(format!("\"{name}\" = ?"));
                values.push(sql_value(conn, field, given)?);
            }
        }
    }
    if let Some(date) = table.date_field() {
        for (flag, operator) in [("from", ">="), ("to", "<=")] {
            if let Some(day) = input.date(flag) {
                conditions.push(format!("\"{}\" {operator} ?", date.column()));
                values.push(Sql::Text(day.to_string()));
            }
        }
    }
    let limit = input.integer("limit").unwrap_or(DEFAULT_LIMIT);
    if limit < 1 {
        return Err(Error::usage("--limit must be at least 1."));
    }
    values.push(Sql::Integer(limit));
    let filter = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };
    let mut statement = conn.prepare(&format!(
        "SELECT * FROM {} {filter} ORDER BY {} LIMIT ?",
        table.name, table.order
    ))?;
    let rows = statement
        .query_map(params_from_iter(values), present::raw_row)?
        .map(|row| row.map(present::record))
        .collect::<rusqlite::Result<Vec<Value>>>()?;
    Ok(Value::Array(rows))
}

fn target(table: &Table, conn: &Connection, input: &Input) -> Result<i64> {
    let given = input
        .text("id")
        .ok_or_else(|| Error::usage(format!("Say which {} by its id.", table.singular)))?;
    refs::resolve(conn, table, given)
}

fn finish_write(table: &Table, context: &Context, id: i64) -> Result<Value> {
    if let Some(after_write) = table.after_write {
        after_write(context, id)?;
    }
    get(table, context.conn, id)
}

fn sql_value(conn: &Connection, field: &Field, given: &Given) -> Result<Sql> {
    Ok(match (field.kind, given) {
        (_, Given::Clear) => Sql::Null,
        (Kind::Reference(table), Given::Text(text)) => {
            Sql::Integer(refs::resolve(conn, table, text)?)
        }
        (_, Given::Text(text)) => Sql::Text(text.trim().to_string()),
        (_, Given::Integer(number)) => Sql::Integer(*number),
        (_, Given::Number(number)) => Sql::Real(*number),
        (_, Given::Bool(flag)) => Sql::Integer(i64::from(*flag)),
        (_, Given::Date(date)) => Sql::Text(date.to_string()),
    })
}
