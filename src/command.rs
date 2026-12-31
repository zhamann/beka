use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;

use clap::builder::{BoolValueParser, PossibleValuesParser, TypedValueParser};
use clap::{Arg, ArgAction, ArgMatches};
use jiff::civil::Date;
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::error::Result;
use crate::records::Table;
use crate::{dates, lines, money};

#[derive(Clone, Copy)]
pub enum Kind {
    Text,
    Integer,
    Number,
    Money,
    Date,
    Bool,
    Choice(&'static [&'static str]),
    Reference(&'static Table),
    Lines,
    Words,
    Ids,
    Switch,
}

impl Kind {
    fn labels(self) -> (&'static str, &'static str) {
        match self {
            Self::Text | Self::Words => ("string", "TEXT"),
            Self::Ids => ("string", "ID"),
            Self::Integer => ("integer", "N"),
            Self::Number => ("number", "NUMBER"),
            Self::Money => ("dollars", "DOLLARS"),
            Self::Date => ("date", "YYYY-MM-DD"),
            Self::Bool => ("boolean", "true|false"),
            Self::Switch => ("boolean", "TEXT"),
            Self::Choice(_) => ("choice", "CHOICE"),
            Self::Reference(_) => ("id or name", "ID|NAME"),
            Self::Lines => ("paystub lines (JSON)", "JSON"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Given {
    Text(String),
    Integer(i64),
    Number(f64),
    Bool(bool),
    Date(Date),
    Clear,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Need {
    Optional,
    Default(&'static str),
    Required,
    Positional,
}

#[derive(Clone)]
pub struct Field {
    pub name: &'static str,
    pub kind: Kind,
    pub need: Need,
    pub description: Cow<'static, str>,
}

impl Field {
    pub const fn new(
        name: &'static str,
        kind: Kind,
        need: Need,
        description: Cow<'static, str>,
    ) -> Self {
        Self {
            name,
            kind,
            need,
            description,
        }
    }

    pub const fn optional(name: &'static str, kind: Kind, description: &'static str) -> Self {
        Self::new(name, kind, Need::Optional, Cow::Borrowed(description))
    }

    pub const fn required(name: &'static str, kind: Kind, description: &'static str) -> Self {
        Self::new(name, kind, Need::Required, Cow::Borrowed(description))
    }

    pub const fn positional(name: &'static str, kind: Kind, description: &'static str) -> Self {
        Self::new(name, kind, Need::Positional, Cow::Borrowed(description))
    }

    pub fn column(&self) -> String {
        let name = self.name.replace('-', "_");
        match self.kind {
            Kind::Reference(_) => format!("{name}_id"),
            Kind::Money => format!("{name}_cents"),
            Kind::Text
            | Kind::Integer
            | Kind::Number
            | Kind::Date
            | Kind::Bool
            | Kind::Choice(_)
            | Kind::Lines
            | Kind::Words
            | Kind::Ids
            | Kind::Switch => name,
        }
    }

    fn is_required(&self) -> bool {
        matches!(self.need, Need::Required | Need::Positional)
    }

    fn arg(&self) -> Arg {
        let (_, placeholder) = self.kind.labels();
        let arg = Arg::new(self.name)
            .help(self.description.to_string())
            .required(self.is_required());
        let arg = match self.need {
            Need::Positional => arg.value_name(self.name.to_uppercase()),
            Need::Optional | Need::Default(_) | Need::Required => {
                arg.long(self.name).value_name(placeholder)
            }
        };
        let kind = self.kind;
        let parser = move |text: &str| parse(kind, text);
        match kind {
            Kind::Switch => arg
                .action(ArgAction::SetTrue)
                .value_parser(BoolValueParser::new().map(Given::Bool)),
            Kind::Words => arg.num_args(1..).allow_hyphen_values(true),
            Kind::Ids => arg.num_args(1..),
            Kind::Choice(choices) => {
                arg.value_parser(PossibleValuesParser::new(choices).map(Given::Text))
            }
            Kind::Money | Kind::Number | Kind::Integer => {
                arg.allow_negative_numbers(true).value_parser(parser)
            }
            Kind::Text | Kind::Date | Kind::Bool | Kind::Reference(_) | Kind::Lines => {
                arg.value_parser(parser)
            }
        }
    }

    fn schema(&self) -> Value {
        let (kind, _) = self.kind.labels();
        let mut schema = json!({
            "name": self.name,
            "type": kind,
            "required": self.is_required(),
            "description": self.description,
        });
        if self.need == Need::Positional {
            schema["positional"] = json!(true);
        } else {
            schema["flag"] = json!(format!("--{}", self.name));
        }
        if let Kind::Choice(choices) = self.kind {
            schema["choices"] = json!(choices);
        }
        schema
    }
}

static CHANGE_FIELDS: [Field; 2] = [
    Field::optional(
        "dry-run",
        Kind::Switch,
        "Show what would change, then undo it.",
    ),
    Field::optional("force", Kind::Switch, "Confirm the delete; it's required."),
];

pub struct Context<'a> {
    pub conn: &'a Connection,
    pub today: Date,
}

pub type Action = Box<dyn Fn(&Context, &Input) -> Result<Value>>;

pub enum Handler {
    Catalog(fn(&[Command], &Input) -> Result<Value>),
    File(fn(&Path, &Input) -> Result<Value>),
    Read(Action),
    Write(Action),
    Delete(Action),
}

pub struct Command {
    pub name: String,
    pub summary: String,
    pub keywords: String,
    pub fields: Vec<Field>,
    pub handler: Handler,
}

impl Command {
    pub fn new(name: impl Into<String>, summary: impl Into<String>, handler: Handler) -> Self {
        Self {
            name: name.into(),
            summary: summary.into(),
            keywords: String::new(),
            fields: Vec::new(),
            handler,
        }
    }

    pub fn keywords(mut self, keywords: &str) -> Self {
        self.keywords = format!("{} {keywords}", self.keywords);
        self
    }

    pub fn fields(mut self, fields: impl IntoIterator<Item = Field>) -> Self {
        self.fields.extend(fields);
        self
    }

    pub fn all_fields(&self) -> impl Iterator<Item = &Field> {
        let added = match self.handler {
            Handler::Catalog(_) | Handler::File(_) | Handler::Read(_) => 0,
            Handler::Write(_) => 1,
            Handler::Delete(_) => 2,
        };
        self.fields.iter().chain(&CHANGE_FIELDS[..added])
    }

    pub fn clap(&self, word: &str) -> clap::Command {
        clap::Command::new(word.to_string())
            .about(self.summary.clone())
            .args(self.all_fields().map(Field::arg))
    }

    pub fn schema(&self) -> Value {
        let fields: Vec<Value> = self.all_fields().map(Field::schema).collect();
        json!({ "command": self.name, "summary": self.summary, "fields": fields })
    }

    pub fn input(&self, matches: &ArgMatches) -> Input {
        let given = |field: &Field| match field.kind {
            Kind::Words | Kind::Ids => matches
                .get_many::<String>(field.name)
                .map(|words| Given::Text(words.cloned().collect::<Vec<_>>().join(" "))),
            Kind::Text
            | Kind::Integer
            | Kind::Number
            | Kind::Money
            | Kind::Date
            | Kind::Bool
            | Kind::Choice(_)
            | Kind::Reference(_)
            | Kind::Lines
            | Kind::Switch => matches.get_one::<Given>(field.name).cloned(),
        };
        Input(
            self.all_fields()
                .filter_map(|field| Some((field.name, given(field)?)))
                .collect(),
        )
    }
}

pub struct Input(pub BTreeMap<&'static str, Given>);

impl Input {
    pub fn get(&self, name: &str) -> Option<&Given> {
        self.0.get(name)
    }

    pub fn text(&self, name: &str) -> Option<&str> {
        match self.0.get(name) {
            Some(Given::Text(text)) => Some(text),
            _ => None,
        }
    }

    pub fn integer(&self, name: &str) -> Option<i64> {
        match self.0.get(name) {
            Some(Given::Integer(number)) => Some(*number),
            _ => None,
        }
    }

    pub fn date(&self, name: &str) -> Option<Date> {
        match self.0.get(name) {
            Some(Given::Date(date)) => Some(*date),
            _ => None,
        }
    }

    pub fn switch(&self, name: &str) -> bool {
        matches!(self.0.get(name), Some(Given::Bool(true)))
    }
}

fn parse(kind: Kind, text: &str) -> std::result::Result<Given, String> {
    if text.is_empty() && !matches!(kind, Kind::Text) {
        return Ok(Given::Clear);
    }
    match kind {
        Kind::Money => money::parse_dollars(text).map(Given::Integer),
        Kind::Integer => text
            .parse()
            .ok()
            .map(Given::Integer)
            .ok_or_else(|| format!("\"{text}\" isn't a whole number.")),
        Kind::Number => text
            .parse::<f64>()
            .ok()
            .filter(|number| number.is_finite())
            .map(Given::Number)
            .ok_or_else(|| format!("\"{text}\" isn't a number.")),
        Kind::Bool => match text.to_ascii_lowercase().as_str() {
            "true" | "yes" | "1" => Ok(Given::Bool(true)),
            "false" | "no" | "0" => Ok(Given::Bool(false)),
            _ => Err(format!("\"{text}\" isn't true or false.")),
        },
        Kind::Date => dates::parse(text).map(Given::Date),
        Kind::Lines => lines::parse(text).map(Given::Text),
        Kind::Text
        | Kind::Choice(_)
        | Kind::Reference(_)
        | Kind::Words
        | Kind::Ids
        | Kind::Switch => Ok(Given::Text(text.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Command {
        Command::new(
            "things add",
            "Add a thing.",
            Handler::Delete(Box::new(|_, _| Ok(Value::Null))),
        )
        .fields([
            Field::required("name", Kind::Text, "Its name."),
            Field::optional("cost", Kind::Money, "What it cost."),
            Field::optional("size", Kind::Choice(&["small", "big"]), "How big."),
        ])
    }

    #[test]
    fn one_definition_gives_flags_schema_and_input() {
        let command = sample();
        let matches = command
            .clap("add")
            .try_get_matches_from(["add", "--name", "Lamp", "--cost", "-12.5", "--dry-run"])
            .unwrap();
        let input = command.input(&matches);
        assert_eq!(input.text("name"), Some("Lamp"));
        assert_eq!(input.get("cost"), Some(&Given::Integer(-1250)));
        assert!(input.switch("dry-run"));
        assert!(!input.switch("force"));

        let schema = command.schema();
        let names: Vec<&str> = schema["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| field["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["name", "cost", "size", "dry-run", "force"]);
        assert_eq!(schema["fields"][0]["required"], true);
        assert_eq!(schema["fields"][1]["type"], "dollars");
        assert_eq!(schema["fields"][2]["choices"], json!(["small", "big"]));
    }

    #[test]
    fn rejects_bad_values_while_parsing() {
        let command = sample();
        for args in [
            vec!["add"],
            vec!["add", "--name", "Lamp", "--cost", "12.345"],
            vec!["add", "--name", "Lamp", "--size", "huge"],
        ] {
            assert!(command.clap("add").try_get_matches_from(args).is_err());
        }
    }

    #[test]
    fn empty_values_clear_optional_fields() {
        assert_eq!(parse(Kind::Money, ""), Ok(Given::Clear));
        assert_eq!(parse(Kind::Text, ""), Ok(Given::Text(String::new())));
        assert!(parse(Kind::Date, "2026-02-30").is_err());
        assert_eq!(parse(Kind::Bool, "yes"), Ok(Given::Bool(true)));
    }
}
