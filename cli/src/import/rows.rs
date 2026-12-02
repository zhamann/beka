use std::collections::HashMap;

use rusqlite::Connection;

use crate::csv;
use crate::dates::Date;
use crate::error::{Error, Result};

pub const COLUMNS: [&str; 6] = [
    "date",
    "merchant",
    "description",
    "amount",
    "category",
    "account",
];

const ROW_LIMIT: usize = 20_000;
const PROBLEMS_SHOWN: usize = 5;

pub struct Row {
    pub line: usize,
    pub date: String,
    pub merchant: String,
    pub description: String,
    pub amount_cents: i64,
    pub category_id: i64,
    pub category: String,
    pub account_id: i64,
    pub account: String,
}

pub fn parse_amount(text: &str) -> Option<i64> {
    let value: String = text
        .trim()
        .chars()
        .filter(|c| !matches!(c, '$' | ',') && !c.is_whitespace())
        .collect();
    let (negative, value) = match value.strip_prefix('(').and_then(|v| v.strip_suffix(')')) {
        Some(inner) => (true, inner.to_string()),
        None => (false, value),
    };
    let (sign, digits) = match value.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, value.strip_prefix('+').unwrap_or(&value)),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let all_digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(whole) || (digits.contains('.') && !all_digits(fraction)) {
        return None;
    }
    let mut cents: i64 = whole.parse::<i64>().ok()?.checked_mul(100)?;
    let padded = format!("{fraction:0<3}");
    let (kept, rest) = padded.split_at(2);
    cents += kept.parse::<i64>().ok()?;
    if rest.as_bytes()[0] >= b'5' {
        cents += 1;
    }
    let cents = sign * cents;
    Some(if negative { -cents } else { cents })
}

pub fn parse_date(text: &str) -> Option<String> {
    let value = text.trim();
    let iso = match value.split('/').collect::<Vec<_>>().as_slice() {
        [month, day, year]
            if (1..=2).contains(&month.len())
                && (1..=2).contains(&day.len())
                && year.len() == 4
                && [month, day, year]
                    .iter()
                    .all(|part| part.bytes().all(|b| b.is_ascii_digit())) =>
        {
            format!("{year}-{month:0>2}-{day:0>2}")
        }
        _ => value.to_string(),
    };
    Date::parse(&iso).map(|date| date.to_string())
}

struct Named {
    id: i64,
    name: String,
}

fn named(conn: &Connection, sql: &str) -> Result<HashMap<String, Named>> {
    let mut statement = conn.prepare(sql)?;
    let rows = statement
        .query_map([], |row| {
            Ok(Named {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows
        .into_iter()
        .map(|named| (named.name.to_lowercase(), named))
        .collect())
}

pub fn read(conn: &Connection, text: &str) -> Result<Vec<Row>> {
    let mut lines = csv::parse(text).into_iter();
    let header: Vec<String> = lines
        .next()
        .ok_or_else(|| Error::failed("The file is empty."))?
        .iter()
        .map(|name| name.trim().to_lowercase())
        .collect();
    let missing: Vec<&str> = COLUMNS
        .into_iter()
        .filter(|name| !header.iter().any(|column| column == name))
        .collect();
    if !missing.is_empty() {
        return Err(Error::failed(format!(
            "The file needs {} named {}. Its first row should name these columns: {}.",
            if missing.len() == 1 {
                "a column"
            } else {
                "columns"
            },
            missing.join(", "),
            COLUMNS.join(", ")
        )));
    }
    let lines: Vec<Vec<String>> = lines.collect();
    if lines.len() > ROW_LIMIT {
        return Err(Error::failed(format!(
            "Import at most {ROW_LIMIT} rows at a time."
        )));
    }
    let categories = named(conn, "SELECT id, name FROM categories")?;
    let accounts = named(conn, "SELECT id, name FROM accounts")?;
    let mut rows = Vec::new();
    let mut problems = Vec::new();
    for (index, values) in lines.iter().enumerate() {
        let line = index + 2;
        let column = |name: &str| {
            header
                .iter()
                .position(|column| column == name)
                .and_then(|at| values.get(at))
                .map(|value| value.trim().to_string())
                .unwrap_or_default()
        };
        let mut errors = Vec::new();
        let date = parse_date(&column("date"));
        if date.is_none() {
            errors.push(format!(
                "\"{}\" isn't a date like 2026-11-06",
                column("date")
            ));
        }
        let amount = parse_amount(&column("amount"));
        if amount.is_none() {
            errors.push(format!(
                "\"{}\" isn't an amount like -12.34",
                column("amount")
            ));
        }
        let merchant = column("merchant");
        if merchant.is_empty() {
            errors.push("the merchant is blank".to_string());
        }
        let category = lookup(&categories, &column("category"), "category", &mut errors);
        let account = lookup(&accounts, &column("account"), "account", &mut errors);
        if !column("notes").is_empty() {
            errors.push(
                "it has notes, which transactions no longer keep; leave the notes column empty and save anything worth keeping with beka notes add".to_string(),
            );
        }
        match (date, amount, category, account, errors.is_empty()) {
            (Some(date), Some(amount_cents), Some(category), Some(account), true) => {
                rows.push(Row {
                    line,
                    date,
                    merchant,
                    description: column("description"),
                    amount_cents,
                    category_id: category.id,
                    category: category.name.clone(),
                    account_id: account.id,
                    account: account.name.clone(),
                });
            }
            _ => problems.extend(
                errors
                    .into_iter()
                    .map(|error| format!("line {line}: {error}")),
            ),
        }
    }
    if problems.is_empty() {
        Ok(rows)
    } else {
        Err(Error::failed(problem_sentence(&problems)))
    }
}

fn lookup<'a>(
    known: &'a HashMap<String, Named>,
    name: &str,
    noun: &str,
    errors: &mut Vec<String>,
) -> Option<&'a Named> {
    let found = known.get(&name.to_lowercase());
    if found.is_none() {
        errors.push(if name.is_empty() {
            format!("the {noun} is blank")
        } else {
            format!("there's no {noun} named \"{name}\"")
        });
    }
    found
}

fn problem_sentence(problems: &[String]) -> String {
    let shown = problems[..problems.len().min(PROBLEMS_SHOWN)].join("; ");
    let more = match problems.len().saturating_sub(PROBLEMS_SHOWN) {
        0 => String::new(),
        1 => " (and 1 more problem)".to_string(),
        count => format!(" (and {count} more problems)"),
    };
    format!("Nothing was imported because the file has problems: {shown}{more}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_amounts_like_the_bank_writes_them() {
        let cases = [
            ("-12.34", Some(-1234)),
            ("$1,234.5", Some(123_450)),
            ("(42.10)", Some(-4210)),
            ("+7", Some(700)),
            (" -3.456 ", Some(-346)),
            ("12.", None),
            (".5", None),
            ("abc", None),
            ("", None),
        ];
        for (text, cents) in cases {
            assert_eq!(parse_amount(text), cents, "{text}");
        }
    }

    #[test]
    fn reads_iso_and_us_dates() {
        let cases = [
            ("2026-11-03", Some("2026-11-03")),
            ("11/3/2026", Some("2026-11-03")),
            (" 1/09/2026 ", Some("2026-01-09")),
            ("2/30/2026", None),
            ("2026-1-3", None),
            ("11/3/26", None),
        ];
        for (text, date) in cases {
            assert_eq!(parse_date(text).as_deref(), date, "{text}");
        }
    }
}
