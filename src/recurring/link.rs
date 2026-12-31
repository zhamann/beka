use rusqlite::Connection;

use super::payments::{self, Payment};
use crate::cards;
use crate::command::Context;
use crate::error::Result;

struct Unlinked {
    id: i64,
    merchant: String,
    description: String,
    amount_cents: i64,
}

fn unlinked(conn: &Connection, filter: &str, value: &dyn rusqlite::ToSql) -> Result<Vec<Unlinked>> {
    let mut statement = conn.prepare(&format!(
        "SELECT t.id, t.merchant, t.description, -t.amount_cents FROM transactions t
         JOIN categories c ON c.id = t.category_id
         WHERE {filter} AND t.amount_cents < 0 AND t.recurring_id IS NULL AND t.not_recurring = 0
         ORDER BY t.date, t.id"
    ))?;
    let rows = statement
        .query_map([value], |row| {
            Ok(Unlinked {
                id: row.get(0)?,
                merchant: row.get(1)?,
                description: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                amount_cents: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

pub fn is_fee(text: &str) -> bool {
    let words: Vec<String> = text
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .map(str::to_ascii_lowercase)
        .collect();
    let first_kind = words
        .iter()
        .position(|word| matches!(word.as_str(), "annual" | "membership" | "member"));
    first_kind.is_some_and(|start| words[start + 1..].iter().any(|word| word == "fee"))
}

pub fn candidates(conn: &Connection, payment: &Payment) -> Result<Vec<i64>> {
    let found = match payment.card_id {
        Some(card) => unlinked(conn, "t.account_id = ?1", &card)?
            .into_iter()
            .filter(|charge| is_fee(&format!("{} {}", charge.merchant, charge.description)))
            .collect::<Vec<_>>(),
        None => unlinked(
            conn,
            "lower(t.merchant) = lower(?1) AND c.type = 'spending'",
            &payment.merchant,
        )?
        .into_iter()
        .filter(|charge| payment.matches(&charge.merchant, charge.amount_cents))
        .collect(),
    };
    Ok(found.into_iter().map(|charge| charge.id).collect())
}

pub fn charge_amounts(conn: &Connection, payment: &Payment) -> Result<Vec<i64>> {
    Ok(unlinked(
        conn,
        "lower(t.merchant) = lower(?1) AND c.type = 'spending'",
        &payment.merchant,
    )?
    .into_iter()
    .filter(|charge| payment.matches(&charge.merchant, charge.amount_cents))
    .map(|charge| charge.amount_cents)
    .collect())
}

pub fn link_all(conn: &Connection) -> Result<usize> {
    let mut linked = 0;
    let mut update = conn.prepare("UPDATE transactions SET recurring_id = ?1 WHERE id = ?2")?;
    for payment in payments::load(conn, "status = 'active'", &[])? {
        for id in candidates(conn, &payment)? {
            linked += update.execute((payment.id, id))?;
        }
    }
    Ok(linked)
}

pub fn after_transaction_write(context: &Context, _id: i64) -> Result<()> {
    link_all(context.conn).map(drop)
}

pub fn after_account_write(context: &Context, id: i64) -> Result<()> {
    cards::sync_annual_fee(context, id)?;
    link_all(context.conn).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_card_fees_by_their_words() {
        let cases = [
            ("Everyday Visa ANNUAL MEMBERSHIP FEE", true),
            ("Card annual fee", true),
            ("Member fee", true),
            ("Fee annual", false),
            ("Annualfee", false),
            ("Membershipfee", false),
            ("Late fee", false),
        ];
        for (text, fee) in cases {
            assert_eq!(is_fee(text), fee, "{text}");
        }
    }
}
