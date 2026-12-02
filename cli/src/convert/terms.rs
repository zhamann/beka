use rusqlite::{Connection, OptionalExtension};

use super::prose::{dollars, number, percent, words};
use crate::constraint::finish;
use crate::error::Result;

#[derive(Default)]
pub struct Columns {
    pub interest_rate: Option<f64>,
    pub minimum_payment: Option<i64>,
    pub annual_fee: Option<i64>,
    pub annual_fee_month: Option<i64>,
}

pub struct Terms {
    pub lines: Vec<String>,
    pub columns: Columns,
}

pub fn loan(conn: &Connection, account_id: i64) -> Result<Option<Terms>> {
    let row = conn
        .query_row(
            "SELECT loan_type, interest_rate, minimum_payment, due_day, original_amount, escrow
             FROM old.loans WHERE account_id = ?1",
            [account_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, f64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, Option<i64>>(3)?,
                    row.get::<_, Option<i64>>(4)?,
                    row.get::<_, Option<i64>>(5)?,
                ))
            },
        )
        .optional()?;
    Ok(row.map(|(kind, rate, minimum, due_day, original, escrow)| {
        let mut lines = vec![finish(&format!("Loan type: {}", words(&kind)))];
        lines.extend(due_day.map(|day| format!("Payment due on day {day} of each month.")));
        lines.extend(original.map(|cents| format!("Original amount: {}.", dollars(cents))));
        lines.extend(escrow.map(|cents| {
            format!(
                "Escrow: {} of each payment goes to taxes and insurance.",
                dollars(cents)
            )
        }));
        Terms {
            lines,
            columns: Columns {
                interest_rate: Some(as_percent(rate)),
                minimum_payment: Some(minimum),
                ..Columns::default()
            },
        }
    }))
}

struct Card {
    currency: String,
    point_value: f64,
    base_rate: f64,
    annual_fee: i64,
    annual_fee_month: Option<i64>,
    foreign_fee: bool,
    credit_limit: Option<i64>,
    apr: Option<f64>,
    statement_due_day: Option<i64>,
    carries_balance: bool,
}

pub fn card(conn: &Connection, account_id: i64) -> Result<Option<Terms>> {
    let card = conn
        .query_row(
            "SELECT rewards_currency, point_value, base_rate, annual_fee, annual_fee_month,
               foreign_transaction_fee, credit_limit, apr, statement_due_day, carries_balance
             FROM old.cards WHERE account_id = ?1",
            [account_id],
            |row| {
                Ok(Card {
                    currency: row.get(0)?,
                    point_value: row.get(1)?,
                    base_rate: row.get(2)?,
                    annual_fee: row.get(3)?,
                    annual_fee_month: row.get(4)?,
                    foreign_fee: row.get(5)?,
                    credit_limit: row.get(6)?,
                    apr: row.get(7)?,
                    statement_due_day: row.get(8)?,
                    carries_balance: row.get(9)?,
                })
            },
        )
        .optional()?;
    let Some(card) = card else {
        return Ok(None);
    };
    let mut lines = vec![base_earning(&card)];
    lines.extend(bonuses(conn, account_id, &card.currency)?);
    lines.extend(credits(conn, account_id)?);
    lines.push(
        if card.foreign_fee {
            "Charges a foreign transaction fee."
        } else {
            "No foreign transaction fee."
        }
        .to_string(),
    );
    lines.extend(
        card.credit_limit
            .map(|cents| format!("Credit limit: {}.", dollars(cents))),
    );
    lines.extend(card.apr.map(|apr| format!("APR: {}.", percent(apr))));
    lines.extend(
        card.statement_due_day
            .map(|day| format!("Statement due on day {day} of each month.")),
    );
    if card.carries_balance {
        lines.push("Carries a balance from month to month.".to_string());
    }
    Ok(Some(Terms {
        lines,
        columns: Columns {
            annual_fee: Some(card.annual_fee),
            annual_fee_month: card.annual_fee_month,
            ..Columns::default()
        },
    }))
}

fn as_percent(fraction: f64) -> f64 {
    (fraction * 100.0 * 1e6).round() / 1e6
}

fn earning(rate: f64, currency: &str) -> String {
    match currency {
        "cash" => format!("{}% cash back", number(rate)),
        other => format!("{}x {}", number(rate), words(other)),
    }
}

fn base_earning(card: &Card) -> String {
    let base = format!(
        "Earns {} on everything else",
        earning(card.base_rate, &card.currency)
    );
    match card.currency.as_str() {
        "cash" => format!("{base}."),
        other => format!(
            "{base}, each {} worth {} cents.",
            other.trim_end_matches('s'),
            number(card.point_value)
        ),
    }
}

fn bonuses(conn: &Connection, card_id: i64, currency: &str) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT r.name, b.rate, b.cap, b.cap_period, b.condition, b.year, b.quarter
         FROM old.card_bonuses AS b
         JOIN old.reward_categories AS r ON r.id = b.reward_category_id
         WHERE b.card_id = ?1 ORDER BY b.id",
    )?;
    let rows = statement.query_map([card_id], |row| {
        let category: String = row.get(0)?;
        let rate: f64 = row.get(1)?;
        let cap: Option<i64> = row.get(2)?;
        let cap_period: Option<String> = row.get(3)?;
        let condition: String = row.get(4)?;
        let year: Option<i64> = row.get(5)?;
        let quarter: Option<i64> = row.get(6)?;
        let mut line = format!("Bonus: {} on {category}", earning(rate, currency));
        if !condition.trim().is_empty() {
            line.push_str(&format!(" ({})", condition.trim()));
        }
        if let (Some(cap), Some(period)) = (cap, cap_period) {
            line.push_str(&format!(", up to {} of spending a {period}", dollars(cap)));
        }
        if let (Some(year), Some(quarter)) = (year, quarter) {
            line.push_str(&format!(", only in Q{quarter} {year}"));
        }
        Ok(format!("{line}."))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn credits(conn: &Connection, card_id: i64) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT name, annual_value FROM old.card_credits WHERE card_id = ?1 ORDER BY id",
    )?;
    let rows = statement.query_map([card_id], |row| {
        let name: String = row.get(0)?;
        let value: i64 = row.get(1)?;
        Ok(format!(
            "Credit: {}, worth {} a year.",
            name.trim(),
            dollars(value)
        ))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
