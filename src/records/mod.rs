mod commands;
mod dependents;
mod ops;
pub mod refs;
pub mod tables;

use crate::command::{Context, Field, Kind};
use crate::error::Result;

pub use commands::commands;

pub struct Table {
    pub name: &'static str,
    pub singular: &'static str,
    pub label: Option<&'static str>,
    pub keywords: &'static str,
    pub fields: &'static [Field],
    pub order: &'static str,
    pub after_write: Option<fn(&Context, i64) -> Result<()>>,
}

impl Table {
    fn date_field(&self) -> Option<&Field> {
        self.fields
            .iter()
            .find(|field| matches!(field.kind, Kind::Date))
    }
}

#[cfg(test)]
mod tests;
