use std::collections::BTreeMap;
use std::path::Path;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Arg, ArgAction, ArgMatches};
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::error::Result;
use crate::{lines, money};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Text,
    Integer,
    Number,
    Money,
    Date,
    Bool,
    Choice(&'static [&'static str]),
    Reference(&'static str),
    Lines,
    Words,
    Ids,
    Switch,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Given {
    Text(String),
    Integer(i64),
    Number(f64),
    Bool(bool),
    Clear,
}

#[derive(Clone)]
pub struct Field {
    pub name: String,
    pub kind: Kind,
    pub required: bool,
    pub positional: bool,
    pub description: String,
}

impl Field {
    pub fn flag(name: &str, kind: Kind, description: impl Into<String>) -> Self {
        Self {
            name: name.to_string(),
            kind,
            required: false,
            positional: false,
            description: description.into(),
        }
    }

    pub fn positional(name: &str, kind: Kind, description: impl Into<String>) -> Self {
        Self {
            positional: true,
            required: true,
            ..Self::flag(name, kind, description)
        }
    }

    pub fn required(self) -> Self {
        Self {
            required: true,
            ..self
        }
    }
}

pub struct Change<'a> {
    pub conn: &'a Connection,
    pub today: &'a str,
}

type Reader = Box<dyn Fn(&Connection, &Input) -> Result<Value>>;
pub type Writer = Box<dyn Fn(&Change, &Input) -> Result<Value>>;

pub enum Handler {
    Catalog(fn(&[Command], &Input) -> Result<Value>),
    File(fn(&Path, &Input) -> Result<Value>),
    Files(fn(&Input) -> Result<Value>),
    Read(Reader),
    Write(Writer),
}

pub struct Command {
    pub name: String,
    pub summary: String,
    pub keywords: Vec<&'static str>,
    pub fields: Vec<Field>,
    pub destructive: bool,
    pub handler: Handler,
}

impl Command {
    pub fn new(name: impl Into<String>, summary: impl Into<String>, handler: Handler) -> Self {
        Self {
            name: name.into(),
            summary: summary.into(),
            keywords: Vec::new(),
            fields: Vec::new(),
            destructive: false,
            handler,
        }
    }

    pub fn keywords(mut self, keywords: &[&'static str]) -> Self {
        self.keywords.extend_from_slice(keywords);
        self
    }

    pub fn field(mut self, field: Field) -> Self {
        self.fields.push(field);
        self
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    pub fn writes(&self) -> bool {
        matches!(self.handler, Handler::Write(_) | Handler::Files(_))
    }

    pub fn all_fields(&self) -> Vec<Field> {
        let mut fields = self.fields.clone();
        if self.writes() {
            fields.push(Field::flag(
                "dry-run",
                Kind::Switch,
                "Show what would change, then undo it.",
            ));
        }
        if self.destructive {
            fields.push(Field::flag(
                "force",
                Kind::Switch,
                "Confirm the delete; it's required.",
            ));
        }
        fields
    }

    pub fn clap(&self, word: &str) -> clap::Command {
        self.all_fields().iter().fold(
            clap::Command::new(word.to_string()).about(self.summary.clone()),
            |command, field| command.arg(arg(field)),
        )
    }

    pub fn schema(&self) -> Value {
        let fields: Vec<Value> = self.all_fields().iter().map(field_schema).collect();
        json!({ "command": self.name, "summary": self.summary, "fields": fields })
    }

    pub fn input(&self, matches: &ArgMatches) -> Input {
        let mut values = BTreeMap::new();
        for field in self.all_fields() {
            let given = match field.kind {
                Kind::Switch => Some(Given::Bool(matches.get_flag(&field.name))),
                Kind::Words | Kind::Ids => matches
                    .get_many::<String>(&field.name)
                    .map(|words| Given::Text(words.cloned().collect::<Vec<_>>().join(" "))),
                _ => matches.get_one::<Given>(&field.name).cloned(),
            };
            if let Some(given) = given {
                values.insert(field.name, given);
            }
        }
        Input(values)
    }
}

pub struct Input(pub BTreeMap<String, Given>);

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

    pub fn switch(&self, name: &str) -> bool {
        matches!(self.0.get(name), Some(Given::Bool(true)))
    }
}

fn arg(field: &Field) -> Arg {
    let arg = Arg::new(field.name.clone())
        .help(field.description.clone())
        .required(field.required);
    let arg = if field.positional {
        arg.value_name(field.name.to_uppercase())
    } else {
        arg.long(field.name.clone())
            .value_name(value_name(field.kind))
    };
    match field.kind {
        Kind::Switch => arg.action(ArgAction::SetTrue),
        Kind::Words => arg.num_args(1..).allow_hyphen_values(true),
        Kind::Ids => arg.num_args(1..),
        Kind::Choice(choices) => {
            arg.value_parser(PossibleValuesParser::new(choices).map(Given::Text))
        }
        kind @ (Kind::Money | Kind::Number | Kind::Integer) => arg
            .allow_negative_numbers(true)
            .value_parser(move |text: &str| parse(kind, text)),
        kind => arg.value_parser(move |text: &str| parse(kind, text)),
    }
}

fn value_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Money => "DOLLARS",
        Kind::Date => "YYYY-MM-DD",
        Kind::Bool => "true|false",
        Kind::Integer => "N",
        Kind::Number => "NUMBER",
        Kind::Reference(_) => "ID|NAME",
        Kind::Lines => "JSON",
        Kind::Choice(_) => "CHOICE",
        Kind::Ids => "ID",
        _ => "TEXT",
    }
}

fn parse(kind: Kind, text: &str) -> std::result::Result<Given, String> {
    if text.is_empty() && kind != Kind::Text {
        return Ok(Given::Clear);
    }
    match kind {
        Kind::Money => money::parse_dollars(text).map(Given::Integer),
        Kind::Integer => text
            .parse()
            .map(Given::Integer)
            .map_err(|_| format!("\"{text}\" isn't a whole number.")),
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
        Kind::Date => parse_date(text).map(Given::Text),
        Kind::Lines => lines::parse(text).map(Given::Text),
        _ => Ok(Given::Text(text.to_string())),
    }
}

fn parse_date(text: &str) -> std::result::Result<String, String> {
    let shape = text.len() == 10
        && text.char_indices().all(|(index, c)| match index {
            4 | 7 => c == '-',
            _ => c.is_ascii_digit(),
        });
    if shape {
        Ok(text.to_string())
    } else {
        Err(format!("\"{text}\" isn't a date written YYYY-MM-DD."))
    }
}

fn field_schema(field: &Field) -> Value {
    let mut schema = json!({
        "name": field.name,
        "type": type_name(field.kind),
        "required": field.required,
        "description": field.description,
    });
    if field.positional {
        schema["positional"] = Value::Bool(true);
    } else {
        schema["flag"] = Value::String(format!("--{}", field.name));
    }
    if let Kind::Choice(choices) = field.kind {
        schema["choices"] = json!(choices);
    }
    schema
}

fn type_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Text | Kind::Words | Kind::Ids => "string",
        Kind::Integer => "integer",
        Kind::Number => "number",
        Kind::Money => "dollars",
        Kind::Date => "date",
        Kind::Bool | Kind::Switch => "boolean",
        Kind::Choice(_) => "choice",
        Kind::Reference(_) => "id or name",
        Kind::Lines => "paystub lines (JSON)",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Command {
        Command::new(
            "things add",
            "Add a thing.",
            Handler::Write(Box::new(|_, _| Ok(Value::Null))),
        )
        .field(Field::flag("name", Kind::Text, "Its name.").required())
        .field(Field::flag("cost", Kind::Money, "What it cost."))
        .field(Field::flag(
            "size",
            Kind::Choice(&["small", "big"]),
            "How big.",
        ))
        .destructive()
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
        assert!(parse(Kind::Date, "2026-1-5").is_err());
        assert_eq!(parse(Kind::Bool, "yes"), Ok(Given::Bool(true)));
    }
}
