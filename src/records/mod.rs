mod commands;
mod dependents;
mod ops;
pub mod refs;
pub mod tables;

use rusqlite::Connection;

use crate::command::Kind;
use crate::error::Result;

pub use commands::commands;

pub type AfterWrite = fn(&Connection, i64, &str) -> Result<()>;

pub struct Table {
    pub name: &'static str,
    pub singular: &'static str,
    pub label: Option<&'static str>,
    pub keywords: &'static [&'static str],
    pub columns: &'static [Column],
    pub order: &'static str,
    pub after_write: Option<AfterWrite>,
}

pub struct Column {
    pub flag: &'static str,
    pub column: &'static str,
    pub kind: Kind,
    pub required: bool,
    pub default: Option<&'static str>,
    pub description: &'static str,
}

impl Table {
    fn has_column(&self, name: &str) -> bool {
        self.columns.iter().any(|column| column.column == name)
    }

    fn date_column(&self) -> Option<&Column> {
        self.columns.iter().find(|column| column.kind == Kind::Date)
    }
}

impl Column {
    pub const fn new(
        flag: &'static str,
        column: &'static str,
        kind: Kind,
        description: &'static str,
    ) -> Self {
        Self {
            flag,
            column,
            kind,
            required: false,
            default: None,
            description,
        }
    }

    pub const fn required(self) -> Self {
        Self {
            required: true,
            ..self
        }
    }

    pub const fn default(self, value: &'static str) -> Self {
        Self {
            default: Some(value),
            ..self
        }
    }
}

#[cfg(test)]
mod tests;
