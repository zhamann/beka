use serde_json::Value;

use super::{Table, ops};
use crate::command::{Action, Command, Context, Field, Handler, Input, Kind, Need};
use crate::error::Result;

pub fn commands(table: &'static Table) -> Vec<Command> {
    let Table { name, singular, .. } = table;
    let a_record = with_article(singular);
    let command = |verb: &str, summary: String, handler: Handler, keywords: &str| {
        Command::new(format!("{name} {verb}"), summary, handler)
            .keywords(keywords)
            .keywords(table.keywords)
    };
    let run = |operation: fn(&Table, &Context, &Input) -> Result<Value>| -> Action {
        Box::new(move |context, input| operation(table, context, input))
    };
    let has_details = table.fields.iter().any(|field| field.name == "details");
    vec![
        command(
            "add",
            format!("Add {a_record}."),
            Handler::Write(run(ops::add)),
            "add create new record enter save",
        )
        .fields(table.fields.iter().cloned()),
        command(
            "set",
            format!("Change {a_record}'s fields; the ones left out stay as they are."),
            Handler::Write(run(ops::set)),
            "set change update edit rename modify fix",
        )
        .fields([id_field(table)])
        .fields(table.fields.iter().map(|field| Field {
            need: Need::Optional,
            ..field.clone()
        }))
        .fields(has_details.then(|| {
            Field::optional(
                "append-details",
                Kind::Text,
                "Add a paragraph to the details instead of replacing them.",
            )
        })),
        command(
            "rm",
            format!("Delete {a_record}."),
            Handler::Delete(run(ops::remove)),
            "rm remove delete drop erase",
        )
        .fields([id_field(table)]),
        command(
            "list",
            format!("List {name}, optionally only those matching every filter given."),
            Handler::Read(run(ops::list)),
            "list show all find browse filter",
        )
        .fields(filters(table)),
        command(
            "get",
            format!("Show one {singular}."),
            Handler::Read(run(ops::show)),
            "get show view one detail lookup",
        )
        .fields([id_field(table)]),
    ]
}

fn filters(table: &Table) -> Vec<Field> {
    let name = table.name;
    let columns = table
        .fields
        .iter()
        .filter(|field| !matches!(field.kind, Kind::Lines))
        .map(|field| {
            let matching = if matches!(field.kind, Kind::Text) {
                "contains this text"
            } else {
                "is this"
            };
            Field {
                need: Need::Optional,
                description: format!("Only {name} whose {} {matching}.", field.name).into(),
                ..field.clone()
            }
        });
    let days = table.date_field().into_iter().flat_map(|date| {
        [("from", "after"), ("to", "before")].map(|(flag, side)| {
            Field::new(
                flag,
                Kind::Date,
                Need::Optional,
                format!("Only {name} with a {} on or {side} this.", date.name).into(),
            )
        })
    });
    let limit = Field::new(
        "limit",
        Kind::Integer,
        Need::Optional,
        format!("At most this many; {} when left out.", ops::DEFAULT_LIMIT).into(),
    );
    columns.chain(days).chain([limit]).collect()
}

fn id_field(table: &Table) -> Field {
    let label = table
        .label
        .map(|label| format!(", or its {label}"))
        .unwrap_or_default();
    Field::new(
        "id",
        Kind::Text,
        Need::Positional,
        format!("The {}'s id{label}.", table.singular).into(),
    )
}

fn with_article(noun: &str) -> String {
    let article = if noun.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {noun}")
}
