use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::error::ErrorKind;
use clap::{Arg, ArgMatches, value_parser};
use rusqlite::TransactionBehavior;
use serde_json::{Value, json};

use crate::command::{Change, Command, Handler, Input, Writer};
use crate::constraint;
use crate::error::{Error, Result};
use crate::{activity, backup, db, registry, suggest};

const ABOUT: &str = "Beka keeps a household's financial records. Find a command with `beka search \"<task>\"`, read its fields with `beka schema <command>`, then run it. Results are JSON on stdout; errors are one sentence on stderr.";

pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

impl Outcome {
    fn printed(value: &Value) -> Self {
        Self {
            stdout: format!(
                "{}\n",
                serde_json::to_string_pretty(value).unwrap_or_default()
            ),
            stderr: String::new(),
            code: 0,
        }
    }

    fn failed(error: &Error) -> Self {
        Self {
            stdout: String::new(),
            stderr: format!("{}\n", error.message()),
            code: error.exit_code(),
        }
    }
}

pub fn run<I, T>(args: I, locate: impl FnOnce() -> Result<PathBuf>) -> Outcome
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
    let given = matches.get_one::<PathBuf>("db").cloned();
    let (name, leaf) = leaf(&matches);
    let Some(command) = commands.iter().find(|command| command.name == name) else {
        return Outcome::failed(&Error::usage(suggest::unknown(&commands, &name)));
    };
    let input = command.input(leaf);
    let path = move || given.map(Ok).unwrap_or_else(locate);
    match execute(&commands, command, &input, path) {
        Ok(value) => Outcome::printed(&value),
        Err(error) => Outcome::failed(&error),
    }
}

pub fn tree(commands: &[Command]) -> clap::Command {
    let mut root = clap::Command::new("beka")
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
    let mut groups: Vec<(&str, Vec<(&str, &Command)>)> = Vec::new();
    for command in commands {
        match command.name.split_once(' ') {
            None => root = root.subcommand(command.clap(&command.name)),
            Some((group, verb)) => match groups.iter_mut().find(|(name, _)| *name == group) {
                Some((_, members)) => members.push((verb, command)),
                None => groups.push((group, vec![(verb, command)])),
            },
        }
    }
    for (group, members) in groups {
        let verbs: Vec<&str> = members.iter().map(|(verb, _)| *verb).collect();
        let parent = clap::Command::new(group.to_string())
            .about(format!("Work with {group}: {}.", verbs.join(", ")))
            .subcommand_required(true)
            .arg_required_else_help(true)
            .disable_help_subcommand(true);
        root = root.subcommand(members.iter().fold(parent, |parent, (verb, command)| {
            parent.subcommand(command.clap(verb))
        }));
    }
    root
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
    path: impl FnOnce() -> Result<PathBuf>,
) -> Result<Value> {
    match &command.handler {
        Handler::Catalog(handler) => handler(commands, input),
        Handler::File(handler) => handler(&path()?, input),
        Handler::Read(handler) => handler(&db::open(&path()?)?, input),
        Handler::Write(handler) => write(handler, command.destructive, &path()?, input),
    }
}

fn write(handler: &Writer, destructive: bool, path: &Path, input: &Input) -> Result<Value> {
    let dry_run = input.switch("dry-run");
    if destructive && !dry_run && !input.switch("force") {
        return Err(Error::usage(
            "Deleting needs --force. Add --dry-run instead to see what would change.",
        ));
    }
    let mut conn = db::open(path)?;
    let today = db::today(&conn)?;
    if !dry_run {
        backup::daily(&conn, path, &today, backup::KEEP)?;
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let start = activity::last_id(&tx)?;
    let result = handler(
        &Change {
            conn: &tx,
            today: &today,
        },
        input,
    )?;
    if dry_run {
        let changes = activity::since(&tx, start)?;
        tx.rollback()?;
        return Ok(json!({ "dry_run": true, "result": result, "changes": changes }));
    }
    tx.commit()?;
    Ok(result)
}

fn refused(commands: &[Command], args: &[OsString], error: &clap::Error) -> Outcome {
    match error.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => Outcome {
            stdout: error.to_string(),
            stderr: String::new(),
            code: 0,
        },
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => Outcome {
            stdout: String::new(),
            stderr: error.to_string(),
            code: 2,
        },
        ErrorKind::InvalidSubcommand => {
            Outcome::failed(&Error::usage(suggest::unknown(commands, &typed(args))))
        }
        _ => Outcome::failed(&Error::usage(usage_sentence(error))),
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

fn usage_sentence(error: &clap::Error) -> String {
    let rendered = error.to_string();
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

    fn beka(db: &Path, args: &[&str]) -> Outcome {
        let mut full = vec![
            "beka".to_string(),
            "--db".to_string(),
            db.display().to_string(),
        ];
        full.extend(args.iter().map(|arg| arg.to_string()));
        run(full, || unreachable!("tests always pass --db"))
    }

    fn json(outcome: &Outcome) -> Value {
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        serde_json::from_str(&outcome.stdout).unwrap()
    }

    #[test]
    fn dry_runs_show_the_changes_then_undo_them() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("beka.db");
        let shown = json(&beka(
            &db,
            &["members", "add", "--name", "Sam", "--dry-run"],
        ));
        assert_eq!(shown["dry_run"], true);
        assert_eq!(shown["result"]["name"], "Sam");
        assert_eq!(shown["changes"][0]["action"], "insert");
        assert_eq!(json(&beka(&db, &["members", "list"])), json!([]));
        assert!(!dir.path().join("backups").exists());

        json(&beka(&db, &["members", "add", "--name", "Sam"]));
        assert!(dir.path().join("backups").is_dir());
        json(&beka(&db, &["members", "rm", "Sam", "--dry-run"]));
        assert_eq!(json(&beka(&db, &["members", "list"]))[0]["name"], "Sam");
    }

    #[test]
    fn deletes_need_force() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("beka.db");
        json(&beka(&db, &["members", "add", "--name", "Sam"]));
        let outcome = beka(&db, &["members", "rm", "Sam"]);
        assert_eq!(outcome.code, 2);
        assert!(outcome.stderr.starts_with("Deleting needs --force."));
    }

    #[test]
    fn catalog_commands_never_touch_a_database() {
        let found = json(&run(["beka", "search", "add", "a", "note"], || {
            unreachable!("search needs no database")
        }));
        assert_eq!(found[0]["command"], "notes add");
        let schema = json(&run(["beka", "schema", "notes", "add"], || {
            unreachable!("schema needs no database")
        }));
        assert_eq!(schema["command"], "notes add");
    }

    #[test]
    fn usage_errors_are_one_sentence_with_exit_code_two() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("beka.db");
        let cases: [(&[&str], &str); 3] = [
            (
                &["acounts", "add"],
                "\"acounts add\" isn't a beka command. Closest: accounts add",
            ),
            (
                &["transactions", "add", "--amount", "1.234"],
                "Invalid value",
            ),
            (
                &["members", "add"],
                "The following required arguments were not provided",
            ),
        ];
        for (args, start) in cases {
            let outcome = beka(&db, args);
            assert_eq!(outcome.code, 2, "{args:?}");
            assert!(outcome.stderr.starts_with(start), "{}", outcome.stderr);
            assert_eq!(outcome.stderr.lines().count(), 1, "{}", outcome.stderr);
        }
        assert!(!db.exists());
    }

    #[test]
    fn help_goes_to_stdout() {
        let outcome = run(["beka", "--help"], || unreachable!());
        assert_eq!(outcome.code, 0);
        assert!(outcome.stdout.contains("beka search"));
    }

    #[test]
    fn reads_the_typed_command_from_the_arguments() {
        let args = ["beka", "--db", "x.db", "acounts", "ad", "--name"].map(OsString::from);
        assert_eq!(typed(&args), "acounts ad");
    }
}
