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
            Self::Pretty => serde_json::to_string_pretty(value),
            Self::Compact => serde_json::to_string(value),
        }
        .unwrap_or_default()
    }
}

pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

impl Outcome {
    fn printed(value: &Value, layout: Layout) -> Self {
        Self {
            stdout: format!("{}\n", layout.write(value)),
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

pub fn run<I, T>(
    args: I,
    layout: Layout,
    today: Date,
    locate: impl FnOnce() -> Result<PathBuf>,
) -> Outcome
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
    match execute(&commands, command, &input, today, path) {
        Ok(value) => Outcome::printed(&value, layout),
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
        if let Some((group, verb)) = command.name.split_once(' ') {
            match groups.iter_mut().find(|(name, _)| *name == group) {
                Some((_, members)) => members.push((verb, command)),
                None => groups.push((group, vec![(verb, command)])),
            }
        }
    }
    for command in commands
        .iter()
        .filter(|command| !command.name.contains(' '))
    {
        if !groups.iter().any(|(group, _)| *group == command.name) {
            root = root.subcommand(command.clap(&command.name));
        }
    }
    for (group, members) in groups {
        let own = commands.iter().find(|command| command.name == group);
        root = root.subcommand(members.iter().fold(
            group_parent(group, own, &members),
            |parent, (verb, command)| parent.subcommand(command.clap(verb)),
        ));
    }
    root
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
        Handler::Write(handler) => write(handler, command.destructive, &path()?, today, input),
    }
}

fn write(
    handler: &Action,
    destructive: bool,
    path: &Path,
    today: Date,
    input: &Input,
) -> Result<Value> {
    let dry_run = input.switch("dry-run");
    if destructive && !dry_run && !input.switch("force") {
        return Err(Error::usage(
            "Deleting needs --force. Add --dry-run instead to see what would change.",
        ));
    }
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
    use jiff::civil::date;

    const TODAY: Date = date(2026, 11, 6);

    fn beka(db: &Path, args: &[&str]) -> Outcome {
        let mut full = vec![
            "beka".to_string(),
            "--db".to_string(),
            db.display().to_string(),
        ];
        full.extend(args.iter().map(|arg| arg.to_string()));
        run(full, Layout::Compact, TODAY, || {
            unreachable!("tests always pass --db")
        })
    }

    fn household() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("beka.db");
        assert_eq!(json(&beka(&db, &["init"]))["created"], true);
        (dir, db)
    }

    fn json(outcome: &Outcome) -> Value {
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        serde_json::from_str(&outcome.stdout).unwrap()
    }

    #[test]
    fn dry_runs_show_the_changes_then_undo_them() {
        let (dir, db) = household();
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
        let (_dir, db) = household();
        json(&beka(&db, &["members", "add", "--name", "Sam"]));
        let outcome = beka(&db, &["members", "rm", "Sam"]);
        assert_eq!(outcome.code, 2);
        assert!(outcome.stderr.starts_with("Deleting needs --force."));
    }

    #[test]
    fn catalog_commands_never_touch_a_database() {
        let found = json(&run(
            ["beka", "search", "add", "a", "note"],
            Layout::Compact,
            TODAY,
            || unreachable!("search needs no database"),
        ));
        assert_eq!(found[0]["command"], "notes add");
        let schema = json(&run(
            ["beka", "schema", "notes", "add"],
            Layout::Compact,
            TODAY,
            || unreachable!("schema needs no database"),
        ));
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
    fn only_init_creates_a_database() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("typo.db");
        let missing = format!(
            "No Beka database at {}. Run `beka init` to create one.\n",
            db.display()
        );
        for args in [
            &["members", "list"][..],
            &["members", "add", "--name", "Sam"],
            &["members", "add", "--name", "Sam", "--dry-run"],
            &["sql", "SELECT 1"],
            &["notes", "search", "insurance"],
        ] {
            let outcome = beka(&db, args);
            assert_eq!(
                (outcome.code, outcome.stderr),
                (1, missing.clone()),
                "{args:?}"
            );
            assert!(outcome.stdout.is_empty());
        }
        assert!(!db.exists());
        assert!(!dir.path().join("backups").exists());
    }

    #[test]
    fn prints_compact_or_pretty_json() {
        let (_dir, db) = household();
        let args = ["beka", "--db", db.to_str().unwrap(), "categories", "list"];
        let compact = run(args, Layout::Compact, TODAY, || unreachable!()).stdout;
        let pretty = run(args, Layout::Pretty, TODAY, || unreachable!()).stdout;
        assert_eq!(compact.lines().count(), 1);
        assert!(pretty.lines().count() > 1);
        assert_eq!(
            serde_json::from_str::<Value>(&compact).unwrap(),
            serde_json::from_str::<Value>(&pretty).unwrap()
        );
    }

    #[test]
    fn help_goes_to_stdout() {
        let outcome = run(
            ["beka", "--help"],
            Layout::Compact,
            TODAY,
            || unreachable!(),
        );
        assert_eq!(outcome.code, 0);
        assert!(outcome.stdout.contains("beka search"));
    }
}
