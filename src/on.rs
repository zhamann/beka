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
    pub on: Date,
    pub first: Month,
    pub last: Month,
}

impl Months {
    pub fn read(context: &Context, input: &Input) -> Result<Self> {
        let on = day(context, input);
        let this = Month::of(on);
        let given = |name: &str, otherwise: Month| match input.text(name) {
            None => Ok(otherwise),
            Some(text) => Month::parse(text)
                .ok_or_else(|| Error::usage(format!("\"{text}\" isn't a month written YYYY-MM."))),
        };
        let first = given("from", this.shift(-12))?;
        let last = given("to", this)?.min(this);
        if first > last {
            return Err(Error::usage(format!(
                "--from {first} comes after the last month shown, {last}."
            )));
        }
        Ok(Self { on, first, last })
    }

    pub fn shown(&self) -> impl Iterator<Item = Month> {
        std::iter::successors(Some(self.first), |month| {
            Some(month.shift(1)).filter(|next| *next <= self.last)
        })
    }

    pub fn is_complete(&self, month: Month) -> bool {
        month != Month::of(self.on)
    }

    pub fn complete(&self) -> impl Iterator<Item = Month> {
        self.shown().filter(|month| self.is_complete(*month))
    }

    pub fn current(&self) -> Option<Month> {
        Some(self.last).filter(|month| !self.is_complete(*month))
    }

    pub fn range(&self) -> (Date, Date) {
        (self.first.first, self.last.last())
    }
}
