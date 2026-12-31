use std::fmt;

use jiff::ToSpan;
use jiff::civil::Date;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
use serde::{Serialize, Serializer};

pub fn parse(text: &str) -> Result<Date, String> {
    text.parse::<Date>()
        .ok()
        .filter(|date| date.to_string() == text)
        .ok_or_else(|| format!("\"{text}\" isn't a date written YYYY-MM-DD."))
}

pub fn add_months(date: Date, months: i64) -> Date {
    date.saturating_add(months.months())
}

pub fn add_days(date: Date, days: i64) -> Date {
    date.saturating_add(days.days())
}

pub fn days_between(from: Date, to: Date) -> i64 {
    i64::from((to - from).get_days())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month {
    pub first: Date,
}

impl Month {
    pub fn of(date: Date) -> Self {
        Self {
            first: date.first_of_month(),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        parse(&format!("{text}-01")).ok().map(Self::of)
    }

    pub fn shift(self, months: i64) -> Self {
        Self::of(add_months(self.first, months))
    }

    pub fn last(self) -> Date {
        self.first.last_of_month()
    }

    pub fn name(self) -> String {
        self.first.strftime("%B %Y").to_string()
    }
}

impl fmt::Display for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.first.strftime("%Y-%m"))
    }
}

impl Serialize for Month {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl FromSql for Month {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        Self::parse(value.as_str()?).ok_or(FromSqlError::InvalidType)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_real_dates_in_one_form() {
        assert_eq!(parse("2024-02-29").unwrap().to_string(), "2024-02-29");
        for bad in [
            "2026-02-29",
            "2026-13-01",
            "2026-1-05",
            "20260105",
            "2026-01-05T10:00",
            "2026-01-00",
            "x",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert_eq!(Month::parse("2025-13"), None);
    }

    #[test]
    fn walks_and_names_months() {
        let october = Month::parse("2025-10").unwrap();
        assert_eq!(october.shift(3).to_string(), "2026-01");
        assert_eq!(october.shift(-10).to_string(), "2024-12");
        assert_eq!(october.name(), "October 2025");
        assert_eq!(october.last().to_string(), "2025-10-31");
    }
}
