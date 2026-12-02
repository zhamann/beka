use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

fn beka(db: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_beka"))
        .env_clear()
        .arg("--db")
        .arg(db)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn needs_init_before_anything_else() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("beka.db");
    let (code, message) = stderr(&beka(&db, &["members", "list"]));
    assert_eq!(code, 1);
    assert_eq!(
        message,
        format!(
            "No Beka database at {}. Run `beka init` to create one.",
            db.display()
        )
    );
    assert!(!db.exists());

    let created = beka(&db, &["init"]);
    assert_eq!(
        created.stdout.iter().filter(|byte| **byte == b'\n').count(),
        1
    );
    assert_eq!(stdout(&created)["created"], true);
    assert_eq!(
        stdout(&beka(&db, &["members", "list"])),
        Value::Array(Vec::new())
    );
}

fn stdout(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    serde_json::from_slice(&output.stdout).unwrap()
}

fn stderr(output: &Output) -> (i32, String) {
    assert!(output.stdout.is_empty());
    (
        output.status.code().unwrap(),
        String::from_utf8_lossy(&output.stderr)
            .trim_end()
            .to_string(),
    )
}

#[test]
fn records_a_household_through_the_binary() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("beka.db");
    stdout(&beka(&db, &["init"]));

    stdout(&beka(&db, &["members", "add", "--name", "Sam"]));
    let card = stdout(&beka(
        &db,
        &[
            "accounts",
            "add",
            "--name",
            "Travel",
            "--kind",
            "credit_card",
            "--owner",
            "Sam",
            "--annual-fee",
            "95",
        ],
    ));
    assert_eq!(card["annual_fee"].to_string(), "95.00");

    let charge = stdout(&beka(
        &db,
        &[
            "transactions",
            "add",
            "--date",
            "2026-11-03",
            "--account",
            "Travel",
            "--merchant",
            "Cafe",
            "--amount",
            "-4.50",
        ],
    ));
    assert_eq!(charge["amount"].to_string(), "-4.50");

    let rows = stdout(&beka(
        &db,
        &["sql", "SELECT table_name, action FROM activity ORDER BY id"],
    ));
    let logged: Vec<String> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|row| format!("{} {}", row["table_name"], row["action"]).replace('"', ""))
        .collect();
    assert_eq!(
        logged,
        [
            "members insert",
            "accounts insert",
            "recurring insert",
            "transactions insert",
        ]
    );
    assert!(dir.path().join("backups").read_dir().unwrap().count() == 1);
}

#[test]
fn reports_failures_on_stderr_with_exit_codes() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("beka.db");
    stdout(&beka(&db, &["init"]));
    stdout(&beka(&db, &["members", "add", "--name", "Sam"]));

    assert_eq!(
        stderr(&beka(&db, &["members", "add", "--name", "SAM"])),
        (1, "Another member already has that name.".to_string())
    );
    assert_eq!(
        stderr(&beka(&db, &["sql", "UPDATE members SET name = 'Jo'"])),
        (1, "Only reads are allowed in sql.".to_string())
    );
    let (code, message) = stderr(&beka(&db, &["membrs", "lst"]));
    assert_eq!(code, 2);
    assert!(message.contains("Closest: members list"), "{message}");
}

#[test]
fn search_and_schema_describe_the_commands() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("beka.db");
    let found = stdout(&beka(&db, &["search", "record a paycheck"]));
    assert_eq!(found[0]["command"], "paystubs add");
    assert!(found.as_array().unwrap().len() <= 5);

    let schema = stdout(&beka(&db, &["schema", "paystubs add"]));
    let names: Vec<&str> = schema["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|field| field["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["job", "date", "gross", "net", "lines", "dry-run"]);
    assert!(!db.exists());
}
