use rusqlite::Connection;
use serde_json::{Value, json};

use super::link::{link_all, unlinked};
use super::payments::{self, Rule, Status, standing};
use super::schedule::median;
use crate::command::{Context, Input};
use crate::error::{Error, Result};
use crate::records::{Table, refs, tables};

fn reference(conn: &Connection, input: &Input, field: &str, table: &Table) -> Result<Option<i64>> {
    input
        .text(field)
        .map(|given| refs::resolve(conn, table, given))
        .transpose()
}

fn spread_wide(amounts: &[i64]) -> bool {
    let (Some(low), Some(high)) = (amounts.iter().min(), amounts.iter().max()) else {
        return false;
    };
    (high - low) * 10 > median(amounts)
}

pub fn add(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let merchant = input.text("merchant").unwrap_or_default().trim();
    let amount = input.integer("amount");
    let rule = match (input.text("match-mode"), amount) {
        (Some("near"), Some(cents)) => Rule::Near(cents),
        (Some("near"), None) => {
            return Err(Error::usage(
                "Matching charges near an amount needs that amount; add --amount.",
            ));
        }
        _ => Rule::Any,
    };
    let category = reference(conn, input, "category", &tables::CATEGORIES)?;
    let account = reference(conn, input, "account", &tables::ACCOUNTS)?;
    let amounts: Vec<i64> = unlinked(conn, merchant, rule)?
        .iter()
        .map(|charge| charge.amount_cents)
        .collect();
    let usual = if spread_wide(&amounts) {
        "average"
    } else {
        "latest"
    };
    conn.execute(
        "INSERT INTO recurring (merchant, name, frequency, match_mode, reference_amount_cents,
           amount_mode, anchor_date, category_id, account_id, status, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'active', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
        (
            merchant,
            input.text("name").map_or(merchant, str::trim),
            input.text("frequency"),
            rule.match_mode(),
            amount,
            input.text("amount-mode").unwrap_or(usual),
            input.date("anchor"),
            category,
            account,
        ),
    )?;
    let id = conn.last_insert_rowid();
    link_all(conn)?;
    shown(context, id)
}

fn shown(context: &Context, id: i64) -> Result<Value> {
    let payment = payments::one(context.conn, id)?;
    Ok(json!(standing(context.conn, payment, context.today)?))
}

pub fn set_status(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let payment = payments::resolve(conn, input.text("payment").unwrap_or_default())?;
    let status = input.text("status").unwrap_or("active");
    if matches!(payment.rule, Rule::CardFee { .. }) && status != "active" {
        return Err(Error::failed(format!(
            "{} follows its card; change the card's annual fee instead.",
            payment.name
        )));
    }
    conn.execute(
        "UPDATE recurring SET status = ?1 WHERE id = ?2 AND status <> ?1",
        (status, payment.id),
    )?;
    match status {
        "dismissed" => {
            conn.execute(
                "UPDATE transactions SET recurring_id = NULL WHERE recurring_id = ?1",
                [payment.id],
            )?;
        }
        "active" => {
            conn.execute(
                "UPDATE recurring SET checked_at = ?1 WHERE id = ?2",
                (context.today, payment.id),
            )?;
            link_all(conn)?;
        }
        _ => {}
    }
    shown(context, payment.id)
}

fn transaction_ids(conn: &Connection, input: &Input) -> Result<Vec<i64>> {
    let ids = refs::resolve_all(
        conn,
        &tables::TRANSACTIONS,
        input.text("transactions").unwrap_or_default(),
    )?;
    if ids.is_empty() {
        return Err(Error::usage("Give the transactions by their ids."));
    }
    Ok(ids)
}

pub fn link(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let payment = payments::resolve(conn, input.text("to").unwrap_or_default())?;
    if payment.status == Status::Dismissed {
        return Err(Error::failed(format!(
            "{} is dismissed; set its status to active first.",
            payment.name
        )));
    }
    let ids = transaction_ids(conn, input)?;
    for id in &ids {
        let charged: bool = conn.query_row(
            "SELECT amount_cents < 0 FROM transactions WHERE id = ?1",
            [id],
            |row| row.get(0),
        )?;
        if !charged {
            return Err(Error::failed(format!(
                "Transaction {id} is money coming in; only charges can be recurring."
            )));
        }
        conn.execute(
            "UPDATE transactions SET recurring_id = ?1, not_recurring = 0
             WHERE id = ?2 AND (recurring_id IS NOT ?1 OR not_recurring <> 0)",
            (payment.id, id),
        )?;
    }
    Ok(json!({
        "linked": ids,
        "payment": shown(context, payment.id)?,
    }))
}

pub fn unlink(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let ids = transaction_ids(conn, input)?;
    for id in &ids {
        conn.execute(
            "UPDATE transactions SET recurring_id = NULL, not_recurring = 1
             WHERE id = ?1 AND (recurring_id IS NOT NULL OR not_recurring <> 1)",
            [id],
        )?;
    }
    Ok(json!({ "unlinked": ids }))
}
