use rusqlite::Connection;

use crate::command::{Field, Input, Kind};
use crate::dates::{Date, Month};
use crate::db;
use crate::error::{Error, Result};

pub fn field() -> Field {
    Field::flag(
        "on",
        Kind::Date,
        "Show things as of this day instead of today.",
    )
}

pub fn day(conn: &Connection, input: &Input) -> Result<Date> {
    match input.text("on") {
        Some(text) => parse(text),
        None => parse(&db::today(conn)?),
    }
}

pub fn parse(text: &str) -> Result<Date> {
    Date::parse(text)
        .ok_or_else(|| Error::usage(format!("\"{text}\" isn't a date written YYYY-MM-DD.")))
}

pub fn month_fields() -> [Field; 2] {
    [
        Field::flag(
            "from",
            Kind::Text,
            "The first month to show, as YYYY-MM; 12 months before --on's month when left out.",
        ),
        Field::flag(
            "to",
            Kind::Text,
            "The last month to show, as YYYY-MM; --on's month when left out, and never later.",
        ),
    ]
}

pub struct Months {
    pub shown: Vec<Month>,
    pub current: Option<Month>,
}

impl Months {
    pub fn complete(&self) -> Vec<Month> {
        self.shown
            .iter()
            .copied()
            .filter(|month| Some(*month) != self.current)
            .collect()
    }
}

pub fn months(input: &Input, on: Date) -> Result<Months> {
    let this = on.month();
    let given = |name: &str| -> Result<Option<Month>> {
        input
            .text(name)
            .map(|text| {
                Month::parse(text).ok_or_else(|| {
                    Error::usage(format!("\"{text}\" isn't a month written YYYY-MM."))
                })
            })
            .transpose()
    };
    let from = given("from")?.unwrap_or_else(|| this.shift(-12));
    let to = given("to")?.unwrap_or(this).min(this);
    if from > to {
        return Err(Error::usage(format!(
            "--from {from} comes after the last month shown, {to}."
        )));
    }
    Ok(Months {
        shown: from.through(to),
        current: (to == this).then_some(this),
    })
}
