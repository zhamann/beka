use jiff::civil::Date;

use crate::command::{Context, Field, Input, Kind};
use crate::dates::Month;
use crate::error::{Error, Result};

pub fn field() -> Field {
    Field::optional(
        "on",
        Kind::Date,
        "Show things as of this day instead of today.",
    )
}

pub fn day(context: &Context, input: &Input) -> Date {
    input.date("on").unwrap_or(context.today)
}

pub fn fields() -> [Field; 3] {
    [
        Field::optional(
            "from",
            Kind::Text,
            "The first month to show, as YYYY-MM; 12 months before --on's month when left out.",
        ),
        Field::optional(
            "to",
            Kind::Text,
            "The last month to show, as YYYY-MM; --on's month when left out, and never later.",
        ),
        field(),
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
    let this = Month::of(on);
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
