use super::{Table, ops};
use crate::command::{Command, Field, Handler, Kind};

pub fn commands(table: &'static Table) -> Vec<Command> {
    vec![
        add(table),
        set(table),
        remove(table),
        list(table),
        get(table),
    ]
}

fn add(table: &'static Table) -> Command {
    let command = Command::new(
        format!("{} add", table.name),
        format!("Add {}.", a(table.singular)),
        Handler::Write(Box::new(move |context, input| {
            ops::add(table, context, input)
        })),
    )
    .keywords(&["add", "create", "new", "record", "enter", "save"])
    .keywords(table.keywords);
    table.columns.iter().fold(command, |command, column| {
        let field = Field::flag(column.flag, column.kind, column.description);
        command.field(if column.required {
            field.required()
        } else {
            field
        })
    })
}

fn set(table: &'static Table) -> Command {
    let mut command = Command::new(
        format!("{} set", table.name),
        format!(
            "Change {}'s fields; the ones left out stay as they are.",
            a(table.singular)
        ),
        Handler::Write(Box::new(move |context, input| {
            ops::set(table, context, input)
        })),
    )
    .keywords(&["set", "change", "update", "edit", "rename", "modify", "fix"])
    .keywords(table.keywords)
    .field(id_field(table));
    for column in table.columns {
        command = command.field(Field::flag(column.flag, column.kind, column.description));
    }
    if table.has_column("details") {
        command = command.field(Field::flag(
            "append-details",
            Kind::Text,
            "Add a paragraph to the details instead of replacing them.",
        ));
    }
    command
}

fn remove(table: &'static Table) -> Command {
    Command::new(
        format!("{} rm", table.name),
        format!("Delete {}.", a(table.singular)),
        Handler::Write(Box::new(move |context, input| {
            ops::remove(table, context, input)
        })),
    )
    .keywords(&["rm", "remove", "delete", "drop", "erase"])
    .keywords(table.keywords)
    .field(id_field(table))
    .destructive()
}

fn list(table: &'static Table) -> Command {
    let mut command = Command::new(
        format!("{} list", table.name),
        format!(
            "List {}, optionally only those matching every filter given.",
            table.name
        ),
        Handler::Read(Box::new(move |context, input| {
            ops::list(table, context.conn, input)
        })),
    )
    .keywords(&["list", "show", "all", "find", "browse", "filter"])
    .keywords(table.keywords);
    for column in table
        .columns
        .iter()
        .filter(|column| column.kind != Kind::Lines)
    {
        let matching = if column.kind == Kind::Text {
            "contains this text"
        } else {
            "is this"
        };
        command = command.field(Field::flag(
            column.flag,
            column.kind,
            format!("Only {} whose {} {matching}.", table.name, column.flag),
        ));
    }
    if let Some(date) = table.date_column() {
        command = command
            .field(Field::flag(
                "from",
                Kind::Date,
                format!("Only {} with a {} on or after this.", table.name, date.flag),
            ))
            .field(Field::flag(
                "to",
                Kind::Date,
                format!(
                    "Only {} with a {} on or before this.",
                    table.name, date.flag
                ),
            ));
    }
    command.field(Field::flag(
        "limit",
        Kind::Integer,
        format!("At most this many; {} when left out.", ops::DEFAULT_LIMIT),
    ))
}

fn get(table: &'static Table) -> Command {
    Command::new(
        format!("{} get", table.name),
        format!("Show one {}.", table.singular),
        Handler::Read(Box::new(move |context, input| {
            ops::show(table, context.conn, input)
        })),
    )
    .keywords(&["get", "show", "view", "one", "detail", "lookup"])
    .keywords(table.keywords)
    .field(id_field(table))
}

fn id_field(table: &Table) -> Field {
    let description = match table.label {
        Some(label) => format!("The {}'s id, or its {label}.", table.singular),
        None => format!("The {}'s id.", table.singular),
    };
    Field::positional("id", Kind::Text, description)
}

fn a(noun: &str) -> String {
    let article = if noun.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {noun}")
}
