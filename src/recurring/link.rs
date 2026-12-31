use rusqlite::Connection;

use super::payments::{self, Rule};
use crate::command::Context;
use crate::error::Result;
use crate::{cards, db};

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

pub struct Charge {
    id: i64,
    text: String,
    pub amount_cents: i64,
}

pub fn unlinked(conn: &Connection, merchant: &str, rule: Rule) -> Result<Vec<Charge>> {
    let account_id = match rule {
        Rule::Any | Rule::Near(_) => None,
        Rule::CardFee { card_id } => Some(card_id),
    };
    let mut charges = db::rows(
        conn,
        "SELECT t.id, t.merchant || ' ' || t.description, -t.amount_cents FROM transactions t
         JOIN categories c ON c.id = t.category_id
         WHERE CASE WHEN ?2 IS NULL THEN lower(t.merchant) = lower(?1) AND c.type = 'spending'
             ELSE t.account_id = ?2 END
           AND t.amount_cents < 0 AND t.recurring_id IS NULL AND t.not_recurring = 0
         ORDER BY t.date, t.id",
        (merchant, account_id),
        |row| {
            Ok(Charge {
                id: row.get(0)?,
                text: row.get(1)?,
                amount_cents: row.get(2)?,
            })
        },
    )?;
    charges.retain(|charge| match rule {
        Rule::Any | Rule::Near(_) => rule.covers(charge.amount_cents),
        Rule::CardFee { .. } => is_fee(&charge.text),
    });
    Ok(charges)
}

pub fn link_all(conn: &Connection) -> Result<usize> {
    let mut linked = 0;
    let mut update = conn.prepare("UPDATE transactions SET recurring_id = ?1 WHERE id = ?2")?;
    for payment in payments::load(conn, "status = 'active'", [])? {
        for charge in unlinked(conn, &payment.merchant, payment.rule)? {
            linked += update.execute((payment.id, charge.id))?;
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
