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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Given;
    use crate::registry;
    use std::collections::BTreeMap;

    fn describe(name: &str) -> Result<Value> {
        let input = Input(BTreeMap::from([(
            "command".to_string(),
            Given::Text(name.to_string()),
        )]));
        run(&registry::commands(), &input)
    }

    #[test]
    fn describes_a_commands_fields() {
        let schema = describe("transactions add").unwrap();
        assert_eq!(schema["command"], "transactions add");
        let amount = schema["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|field| field["name"] == "amount")
            .unwrap();
        assert_eq!(amount["type"], "dollars");
        assert_eq!(amount["required"], true);
        assert_eq!(amount["flag"], "--amount");
    }

    #[test]
    fn suggests_commands_for_a_typo() {
        let error = describe("acounts add").unwrap_err();
        assert!(error.message().contains("accounts add"), "{error}");
        assert_eq!(error.exit_code(), 2);
    }
}
