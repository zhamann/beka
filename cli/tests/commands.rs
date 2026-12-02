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

fn dollars(cents: i64) -> Value {
    let sign = if cents < 0 { "-" } else { "" };
    let magnitude = cents.unsigned_abs();
    serde_json::from_str(&format!("{sign}{}.{:02}", magnitude / 100, magnitude % 100)).unwrap()
}

fn column<T: rusqlite::types::FromSql>(conn: &rusqlite::Connection, sql: &str) -> Vec<T> {
    let mut statement = conn.prepare(sql).unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

#[test]
fn converts_the_web_apps_sample_and_reads_it_back() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("old.db");
    let source = rusqlite::Connection::open(&old).unwrap();
    source
        .execute_batch(include_str!("../../fixtures/v0-sample.sql"))
        .unwrap();
    let new = dir.path().join("new.db");

    let converted = stdout(&beka(
        &new,
        &[
            "convert",
            old.to_str().unwrap(),
            "--to",
            new.to_str().unwrap(),
        ],
    ));
    assert_eq!(converted["counts"]["transactions"], 534);

    let months = ["--from", "2025-10", "--to", "2026-11", "--on", "2026-11-30"];
    let overview = stdout(&beka(&new, &[&["overview"][..], &months].concat()));
    assert_eq!(overview["months"].as_array().unwrap().len(), 14);

    let spending = stdout(&beka(&new, &[&["spending"][..], &months].concat()));
    let mut shown = Vec::new();
    for category in spending["categories"].as_array().unwrap() {
        for (month, spent) in category["by_month"].as_object().unwrap() {
            if spent["total"] != dollars(0) {
                shown.push(format!(
                    "{} {month} {}",
                    category["name"].as_str().unwrap(),
                    spent["total"]
                ));
            }
        }
    }
    shown.sort();
    let mut expected: Vec<String> = column::<String>(
        &source,
        "SELECT c.name || ' ' || substr(t.date, 1, 7) || ' ' || -sum(t.amount)
         FROM transactions AS t JOIN categories AS c ON c.id = t.category_id
         WHERE c.type = 'spending' GROUP BY c.name, substr(t.date, 1, 7)
         HAVING sum(t.amount) <> 0",
    )
    .into_iter()
    .map(|line| {
        let (label, cents) = line.rsplit_once(' ').unwrap();
        format!("{label} {}", dollars(cents.parse().unwrap()))
    })
    .collect();
    expected.sort();
    assert!(expected.len() > 20);
    assert_eq!(shown, expected);

    let recurring = stdout(&beka(&new, &["recurring", "--on", "2026-11-30"]));
    let mut names: Vec<String> = recurring
        .as_array()
        .unwrap()
        .iter()
        .map(|payment| payment["name"].as_str().unwrap().to_string())
        .collect();
    names.sort();
    assert_eq!(
        names,
        column::<String>(
            &source,
            "SELECT name FROM recurring WHERE status = 'active' ORDER BY name"
        )
    );
}
