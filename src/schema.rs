use serde_json::Value;

use crate::command::{Command, Field, Handler, Input, Kind};
use crate::error::{Error, Result};
use crate::suggest;

pub fn command() -> Command {
    Command::new(
        "schema",
        "Describe a command's fields: name, type, whether it's required, and what it means.",
        Handler::Catalog(run),
    )
    .keywords(&[
        "fields",
        "flags",
        "arguments",
        "options",
        "describe",
        "command",
        "input",
        "usage",
    ])
    .field(Field::positional(
        "command",
        Kind::Words,
        "The command to describe, like \"accounts add\".",
    ))
}

fn run(commands: &[Command], input: &Input) -> Result<Value> {
    let name = input.text("command").unwrap_or_default();
    commands
        .iter()
        .find(|command| command.name == name)
        .map(Command::schema)
        .ok_or_else(|| Error::usage(suggest::unknown(commands, name)))
}
