use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::Connection;
use serde::Serialize;

use crate::csv::{self, Record};
use crate::error::{Error, Result};
use crate::money::as_dollars;
use crate::{dates, db};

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

#[derive(Serialize)]
pub struct Row {
    pub line: usize,
    pub date: Date,
    pub merchant: String,
    pub description: String,
    #[serde(serialize_with = "as_dollars")]
    pub amount: i64,
    pub category: String,
    pub account: String,
    #[serde(skip)]
    pub category_id: i64,
    #[serde(skip)]
    pub account_id: i64,
}

fn parse_amount(text: &str) -> Option<i64> {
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

fn parse_date(text: &str) -> Option<Date> {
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
    dates::parse(&iso).ok()
}

struct Named {
    id: i64,
    name: String,
}

struct Known {
    noun: &'static str,
    by_name: HashMap<String, Named>,
}

impl Known {
    fn load(conn: &Connection, noun: &'static str, sql: &str) -> Result<Self> {
        let named = db::rows(conn, sql, [], |row| {
            Ok(Named {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?;
        Ok(Self {
            noun,
            by_name: named
                .into_iter()
                .map(|named| (named.name.to_lowercase(), named))
                .collect(),
        })
    }

    fn find(&self, name: &str) -> std::result::Result<&Named, String> {
        let noun = self.noun;
        if name.is_empty() {
            return Err(format!("the {noun} is blank"));
        }
        self.by_name
            .get(&name.to_lowercase())
            .ok_or_else(|| format!("there's no {noun} named \"{name}\""))
    }
}

struct Header(Vec<String>);

impl Header {
    fn read(record: &Record) -> Result<Self> {
        let names: Vec<String> = record
            .values
            .iter()
            .map(|name| name.trim().to_lowercase())
            .collect();
        let missing: Vec<&str> = COLUMNS
            .into_iter()
            .filter(|name| !names.iter().any(|column| column == name))
            .collect();
        if missing.is_empty() {
            return Ok(Self(names));
        }
        Err(Error::failed(format!(
            "The file needs {} named {}. Its first row should name these columns: {}.",
            if missing.len() == 1 {
                "a column"
            } else {
                "columns"
            },
            missing.join(", "),
            COLUMNS.join(", ")
        )))
    }

    fn value<'a>(&self, record: &'a Record, name: &str) -> &'a str {
        self.0
            .iter()
            .position(|column| column == name)
            .and_then(|at| record.values.get(at))
            .map_or("", |value| value.trim())
    }
}

fn parse_row(
    header: &Header,
    record: &Record,
    categories: &Known,
    accounts: &Known,
) -> std::result::Result<Row, Vec<String>> {
    let value = |name| header.value(record, name);
    let date = parse_date(value("date"))
        .ok_or_else(|| format!("\"{}\" isn't a date like 2026-11-06", value("date")));
    let amount = parse_amount(value("amount"))
        .ok_or_else(|| format!("\"{}\" isn't an amount like -12.34", value("amount")));
    let merchant = Some(value("merchant"))
        .filter(|merchant| !merchant.is_empty())
        .ok_or_else(|| "the merchant is blank".to_string());
    let category = categories.find(value("category"));
    let account = accounts.find(value("account"));
    let notes = Some(())
        .filter(|()| value("notes").is_empty())
        .ok_or_else(|| "it has notes, which transactions no longer keep; leave the notes column empty and save anything worth keeping with beka notes add".to_string());
    match (date, amount, merchant, category, account, notes) {
        (Ok(date), Ok(amount), Ok(merchant), Ok(category), Ok(account), Ok(())) => Ok(Row {
            line: record.line,
            date,
            merchant: merchant.to_string(),
            description: value("description").to_string(),
            amount,
            category: category.name.clone(),
            account: account.name.clone(),
            category_id: category.id,
            account_id: account.id,
        }),
        (date, amount, merchant, category, account, notes) => Err([
            date.err(),
            amount.err(),
            merchant.err(),
            category.err(),
            account.err(),
            notes.err(),
        ]
        .into_iter()
        .flatten()
        .collect()),
    }
}

pub fn read(conn: &Connection, text: &str) -> Result<Vec<Row>> {
    let records = csv::parse(text);
    let (first, records) = records
        .split_first()
        .ok_or_else(|| Error::failed("The file is empty."))?;
    let header = Header::read(first)?;
    if records.len() > ROW_LIMIT {
        return Err(Error::failed(format!(
            "Import at most {ROW_LIMIT} rows at a time."
        )));
    }
    let categories = Known::load(conn, "category", "SELECT id, name FROM categories")?;
    let accounts = Known::load(conn, "account", "SELECT id, name FROM accounts")?;
    let mut rows = Vec::new();
    let mut problems = Vec::new();
    for record in records {
        match parse_row(&header, record, &categories, &accounts) {
            Ok(row) => rows.push(row),
            Err(errors) => problems.extend(
                errors
                    .iter()
                    .map(|error| format!("line {}: {error}", record.line)),
            ),
        }
    }
    if problems.is_empty() {
        Ok(rows)
    } else {
        Err(Error::failed(problem_sentence(&problems)))
    }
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
            let read = parse_date(text).map(|date| date.to_string());
            assert_eq!(read.as_deref(), date, "{text}");
        }
    }
}
