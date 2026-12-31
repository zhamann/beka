use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::error::ErrorKind;
use clap::{Arg, ArgMatches, value_parser};
use jiff::civil::Date;
use rusqlite::TransactionBehavior;
use serde_json::{Value, json};

use crate::command::{Action, Command, Context, Handler, Input};
use crate::constraint;
use crate::error::{Error, Result};
use crate::{activity, backup, db, registry, suggest};

const ABOUT: &str = "Beka keeps a household's financial records. Create the database once with `beka init`. Find a command with `beka search \"<task>\"`, read its fields with `beka schema <command>`, then run it. Results are JSON on stdout; errors are one sentence on stderr. Notes hold what the records don't show yet, like income from an account not imported or a change starting next month: the views include them, so weigh them in your answer, and when the person tells you something like that, save it with `beka notes add`. When a person wants to see a view, draw it with `beka render` and show them the page it writes.";

const CHANGES_SHOWN: usize = 50;

#[derive(Clone, Copy)]
pub enum Layout {
    Pretty,
    Compact,
}

impl Layout {
    fn write(self, value: &Value) -> String {
        match self {
            Self::Pretty => format!("{value:#}\n"),
            Self::Compact => format!("{value}\n"),
        }
    }
}

pub fn run<I, T>(
    args: I,
    layout: Layout,
    today: Date,
    locate: impl FnOnce() -> Result<PathBuf>,
) -> Result<String>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    let commands = registry::commands();
    let matches = match tree(&commands).try_get_matches_from(&args) {
        Ok(matches) => matches,
        Err(error) => return refused(&commands, &args, &error),
    };
    let (name, leaf) = leaf(&matches);
    let command = commands
        .iter()
        .find(|command| command.name == name)
        .ok_or_else(|| Error::usage(suggest::unknown(&commands, &name)))?;
    let given = matches.get_one::<PathBuf>("db").cloned();
    let path = || given.map_or_else(locate, Ok);
    let value = execute(&commands, command, &command.input(leaf), today, path)?;
    Ok(layout.write(&value))
}

pub fn tree(commands: &[Command]) -> clap::Command {
    let root = clap::Command::new("beka")
        .about(ABOUT)
        .version(env!("CARGO_PKG_VERSION"))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .disable_help_subcommand(true)
        .arg(
            Arg::new("db")
                .long("db")
                .global(true)
                .value_name("PATH")
                .value_parser(value_parser!(PathBuf))
                .help("The database file. Without it, BEKA_DB, then the platform data folder."),
        );
    let mut verbs: Vec<(&str, Vec<(&str, &Command)>)> = Vec::new();
    for command in commands {
        let Some((group, verb)) = command.name.split_once(' ') else {
            continue;
        };
        match verbs.last_mut() {
            Some((last, members)) if *last == group => members.push((verb, command)),
            _ => verbs.push((group, vec![(verb, command)])),
        }
    }
    let alone = commands.iter().filter(|command| {
        let word = command.name.as_str();
        !word.contains(' ') && verbs.iter().all(|(group, _)| *group != word)
    });
    root.subcommands(alone.map(|command| command.clap(&command.name)))
        .subcommands(verbs.iter().map(|(group, members)| {
            let own = commands.iter().find(|command| command.name == *group);
            group_parent(group, own, members)
                .subcommands(members.iter().map(|(verb, command)| command.clap(verb)))
        }))
}

fn group_parent(group: &str, own: Option<&Command>, members: &[(&str, &Command)]) -> clap::Command {
    let verbs: Vec<&str> = members.iter().map(|(verb, _)| *verb).collect();
    let parent = match own {
        Some(command) => command
            .clap(group)
            .after_help(format!("Also: {group} {}.", verbs.join(", ")))
            .args_conflicts_with_subcommands(true)
            .subcommand_negates_reqs(true),
        None => clap::Command::new(group.to_string())
            .about(format!("Work with {group}: {}.", verbs.join(", ")))
            .subcommand_required(true)
            .arg_required_else_help(true),
    };
    parent.disable_help_subcommand(true)
}

fn leaf(matches: &ArgMatches) -> (String, &ArgMatches) {
    let mut words = Vec::new();
    let mut current = matches;
    while let Some((name, next)) = current.subcommand() {
        words.push(name);
        current = next;
    }
    (words.join(" "), current)
}

fn execute(
    commands: &[Command],
    command: &Command,
    input: &Input,
    today: Date,
    path: impl FnOnce() -> Result<PathBuf>,
) -> Result<Value> {
    match &command.handler {
        Handler::Catalog(handler) => handler(commands, input),
        Handler::File(handler) => handler(&path()?, input),
        Handler::Read(handler) => {
            let conn = &db::open(&path()?)?;
            handler(&Context { conn, today }, input)
        }
        Handler::Delete(_) if !input.switch("dry-run") && !input.switch("force") => Err(
            Error::usage("Deleting needs --force. Add --dry-run instead to see what would change."),
        ),
        Handler::Write(handler) | Handler::Delete(handler) => {
            write(handler, &path()?, today, input)
        }
    }
}

fn write(handler: &Action, path: &Path, today: Date, input: &Input) -> Result<Value> {
    let dry_run = input.switch("dry-run");
    let mut conn = db::open(path)?;
    if !dry_run {
        backup::daily(&conn, path, today, backup::KEEP)?;
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let start = activity::last_id(&tx)?;
    let result = handler(&Context { conn: &tx, today }, input)?;
    if dry_run {
        let mut changes = activity::since(&tx, start)?;
        tx.rollback()?;
        let more = changes.len().saturating_sub(CHANGES_SHOWN);
        changes.truncate(CHANGES_SHOWN);
        let mut shown = json!({ "dry_run": true, "result": result, "changes": changes });
        if more > 0 {
            shown["more_changes"] = json!(more);
        }
        return Ok(shown);
    }
    tx.commit()?;
    Ok(result)
}

fn refused(commands: &[Command], args: &[OsString], error: &clap::Error) -> Result<String> {
    let (kind, text) = (error.kind(), error.to_string());
    if matches!(kind, ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) {
        Ok(text)
    } else if kind == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand {
        Err(Error::usage(text.trim_end()))
    } else if kind == ErrorKind::InvalidSubcommand {
        Err(Error::usage(suggest::unknown(commands, &typed(args))))
    } else {
        Err(Error::usage(usage_sentence(&text)))
    }
}

fn typed(args: &[OsString]) -> String {
    let mut words = Vec::new();
    let mut rest = args.iter().skip(1).map(|arg| arg.to_string_lossy());
    while let Some(arg) = rest.next() {
        if arg == "--db" {
            rest.next();
        } else if arg.starts_with('-') || words.len() == 2 {
            break;
        } else {
            words.push(arg.into_owned());
        }
    }
    words.join(" ")
}

fn usage_sentence(rendered: &str) -> String {
    let first = rendered.split("\n\n").next().unwrap_or_default();
    let flat = first
        .trim_start_matches("error:")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    format!("{} See --help.", constraint::finish(&flat))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::household::{Household, ON};

    #[test]
    fn dry_runs_show_the_changes_then_undo_them() {
        let household = Household::new();
        let shown = household.run("members add --name Sam --dry-run");
        assert_eq!(shown["dry_run"], true);
        assert_eq!(shown["result"]["name"], "Sam");
        assert_eq!(shown["changes"][0]["action"], "insert");
        assert_eq!(household.run("members list"), json!([]));
        assert!(!household.path("backups").exists());

        household.run("members add --name Sam");
        assert!(household.path("backups").is_dir());
        household.run("members rm Sam --dry-run");
        assert_eq!(household.run("members list")[0]["name"], "Sam");
        let (code, message) = household.fail("members rm Sam");
        assert_eq!(code, 2);
        assert!(message.starts_with("Deleting needs --force."));
    }

    #[test]
    fn usage_errors_are_one_sentence_with_exit_code_two() {
        let household = Household::missing();
        for (command, start) in [
            (
                "acounts add",
                "\"acounts add\" isn't a beka command. Closest: accounts add",
            ),
            (
                "schema acounts add",
                "\"acounts add\" isn't a beka command. Closest: accounts add",
            ),
            ("transactions add --amount 1.234", "Invalid value"),
            (
                "transactions list --from 2026-02-30",
                "Invalid value '2026-02-30'",
            ),
            ("members add", "The following required arguments"),
        ] {
            let (code, message) = household.fail(command);
            assert_eq!(code, 2, "{command}");
            assert!(message.starts_with(start), "{message}");
            assert_eq!(message.lines().count(), 1, "{message}");
        }
    }

    #[test]
    fn only_init_creates_a_database() {
        let household = Household::missing();
        let db = household.path("beka.db");
        let missing = format!(
            "No Beka database at {}. Run `beka init` to create one.",
            db.display()
        );
        for command in [
            "members list",
            "members add --name Sam",
            "members add --name Sam --dry-run",
            "sql 'SELECT 1'",
        ] {
            assert_eq!(household.fail(command), (1, missing.clone()), "{command}");
        }
        assert!(!db.exists());
        assert!(!household.path("backups").exists());
    }

    fn without_a_database(command: &str, layout: Layout) -> String {
        let words = format!("beka {command}");
        run(words.split(' '), layout, ON.parse().unwrap(), || {
            unreachable!("{command} needs no database")
        })
        .unwrap()
    }

    #[test]
    fn describes_itself_without_a_database() {
        let found = without_a_database("search add a note", Layout::Compact);
        assert!(found.starts_with(r#"[{"command":"notes add""#), "{found}");
        assert_eq!(found.lines().count(), 1);
        assert!(without_a_database("--help", Layout::Compact).contains("beka search"));
        let schema = without_a_database("schema transactions add", Layout::Pretty);
        assert!(schema.lines().count() > 1);
        let schema: Value = serde_json::from_str(&schema).unwrap();
        let fields = schema["fields"].as_array().unwrap();
        let amount = fields.iter().find(|field| field["name"] == "amount");
        assert_eq!(
            amount.unwrap(),
            &json!({
                "name": "amount",
                "flag": "--amount",
                "type": "dollars",
                "required": true,
                "description": "Dollars; negative is money out, positive is money in.",
            })
        );
    }
}
