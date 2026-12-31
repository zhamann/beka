use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value, json};

use super::link::{charge_amounts, link_all};
use super::payments::{self, Payment, describe};
use super::schedule::{Frequency, median};
use crate::command::{Context, Given, Input};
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
    let middle = median(amounts);
    middle > 0 && (high - low) * 10 > middle
}

pub fn add(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let merchant = input.text("merchant").unwrap_or_default().trim();
    let name = input.text("name").map(str::trim).unwrap_or(merchant);
    let frequency = input
        .text("frequency")
        .and_then(Frequency::parse)
        .ok_or_else(|| Error::usage("Say how often it charges with --frequency."))?;
    let near_only = input.text("match-mode") == Some("near");
    let amount = match input.get("amount") {
        Some(Given::Integer(cents)) => Some(*cents),
        _ => None,
    };
    if near_only && amount.is_none() {
        return Err(Error::usage(
            "Matching charges near an amount needs that amount; add --amount.",
        ));
    }
    let category = reference(conn, input, "category", &tables::CATEGORIES)?;
    let account = reference(conn, input, "account", &tables::ACCOUNTS)?;
    let mut draft = Payment {
        id: 0,
        merchant: merchant.to_string(),
        name: name.to_string(),
        frequency,
        near_only,
        reference_cents: amount,
        average: false,
        manual_cents: None,
        anchor: input.date("anchor"),
        category_id: category,
        account_id: account,
        card_id: None,
        status: "active".to_string(),
        checked: None,
    };
    draft.average = match input.text("amount-mode") {
        Some(mode) => mode == "average",
        None => spread_wide(&charge_amounts(conn, &draft)?),
    };
    conn.execute(
        "INSERT INTO recurring (merchant, name, frequency, match_mode, reference_amount_cents,
           amount_mode, anchor_date, category_id, account_id, status, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'active', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
        (
            &draft.merchant,
            &draft.name,
            frequency.name(),
            if near_only { "near" } else { "any" },
            amount,
            if draft.average { "average" } else { "latest" },
            draft.anchor,
            category,
            account,
        ),
    )?;
    let id = conn.last_insert_rowid();
    link_all(conn)?;
    describe(conn, &payments::one(conn, id)?, context.today)
}

pub fn set_status(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let payment = payments::resolve(conn, input.text("payment").unwrap_or_default())?;
    let status = input.text("status").unwrap_or("active");
    if payment.card_id.is_some() && status != "active" {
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
    describe(conn, &payments::one(conn, payment.id)?, context.today)
}

fn transaction_ids(conn: &Connection, input: &Input) -> Result<Vec<i64>> {
    let given = input.text("transactions").unwrap_or_default();
    let words: Vec<&str> = given
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|word| !word.is_empty())
        .collect();
    if words.is_empty() {
        return Err(Error::usage("Give the transactions by their ids."));
    }
    words
        .into_iter()
        .map(|word| refs::resolve(conn, &tables::TRANSACTIONS, word))
        .collect()
}

fn charged(conn: &Connection, id: i64) -> Result<bool> {
    let amount: Option<i64> = conn
        .query_row(
            "SELECT amount_cents FROM transactions WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(amount.is_some_and(|amount| amount < 0))
}

pub fn link(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let payment = payments::resolve(conn, input.text("to").unwrap_or_default())?;
    if payment.status == "dismissed" {
        return Err(Error::failed(format!(
            "{} is dismissed; set its status to active first.",
            payment.name
        )));
    }
    let ids = transaction_ids(conn, input)?;
    for id in &ids {
        if !charged(conn, *id)? {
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
        "payment": describe(conn, &payment, context.today)?,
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
