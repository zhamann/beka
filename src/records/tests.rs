use serde_json::Value;
use tempfile::TempDir;

use crate::cli::{Layout, Outcome, run};
use crate::household::ON;

struct Household {
    dir: TempDir,
}

impl Household {
    fn new() -> Self {
        let home = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        home.beka(&["init"]);
        home
    }

    fn try_run(&self, args: &[&str]) -> Outcome {
        let db = self.dir.path().join("beka.db");
        let mut full = vec![
            "beka".to_string(),
            "--db".to_string(),
            db.display().to_string(),
        ];
        full.extend(args.iter().map(|arg| arg.to_string()));
        run(full, Layout::Compact, ON.parse().unwrap(), || {
            unreachable!("tests always pass --db")
        })
    }

    fn beka(&self, args: &[&str]) -> Value {
        let outcome = self.try_run(args);
        assert_eq!(outcome.code, 0, "{args:?}: {}", outcome.stderr);
        serde_json::from_str(&outcome.stdout).unwrap()
    }

    fn fails(&self, args: &[&str]) -> (i32, String) {
        let outcome = self.try_run(args);
        assert!(outcome.stdout.is_empty(), "{args:?}");
        (outcome.code, outcome.stderr.trim_end().to_string())
    }
}

#[test]
fn adds_changes_finds_and_removes_records() {
    let home = Household::new();
    home.beka(&["members", "add", "--name", "Sam"]);
    let account = home.beka(&[
        "accounts", "add", "--name", "Everyday", "--kind", "checking", "--owner", "sam",
    ]);
    assert_eq!(account["owner_id"], 1);

    let changed = home.beka(&[
        "accounts",
        "set",
        "everyday",
        "--details",
        "Joint since 2020",
        "--archived",
        "true",
    ]);
    assert_eq!(changed["archived"], true);
    let appended = home.beka(&["accounts", "set", "1", "--append-details", "Fee-free"]);
    assert_eq!(appended["details"], "Joint since 2020\n\nFee-free");
    let cleared = home.beka(&["accounts", "set", "1", "--owner", ""]);
    assert_eq!(cleared["owner_id"], Value::Null);

    assert_eq!(home.beka(&["accounts", "get", "Everyday"])["id"], 1);
    assert_eq!(
        home.beka(&["accounts", "list", "--kind", "checking"])
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        home.beka(&["accounts", "list", "--kind", "loan"]),
        Value::Array(Vec::new())
    );

    let removed = home.beka(&["accounts", "rm", "Everyday", "--force"]);
    assert_eq!(removed["deleted"]["name"], "Everyday");
    assert_eq!(
        home.fails(&["accounts", "get", "1"]),
        (1, "There's no account 1.".to_string())
    );
}

#[test]
fn transactions_default_to_uncategorized_and_filter_by_date() {
    let home = Household::new();
    home.beka(&[
        "accounts", "add", "--name", "Everyday", "--kind", "checking",
    ]);
    home.beka(&[
        "categories",
        "add",
        "--name",
        "Groceries",
        "--type",
        "spending",
    ]);
    for (date, merchant, amount) in [
        ("2026-10-03", "Corner Market", "-42.10"),
        ("2026-11-04", "Corner Market", "-18"),
        ("2026-11-20", "Paycheck", "1500"),
    ] {
        home.beka(&[
            "transactions",
            "add",
            "--date",
            date,
            "--account",
            "Everyday",
            "--merchant",
            merchant,
            "--amount",
            amount,
        ]);
    }
    let november = home.beka(&[
        "transactions",
        "list",
        "--from",
        "2026-11-01",
        "--to",
        "2026-11-30",
    ]);
    let amounts: Vec<String> = november
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["amount"].to_string())
        .collect();
    assert_eq!(amounts, ["1500.00", "-18.00"]);
    assert_eq!(november[0]["category_id"], 1);

    let moved = home.beka(&["transactions", "set", "1", "--category", "groceries"]);
    assert_eq!(moved["category_id"], 2);
    assert_eq!(
        home.fails(&["categories", "rm", "Groceries", "--force"]),
        (
            1,
            "Category 2 is still used by 1 transaction; move or remove those first.".to_string()
        )
    );
    assert_eq!(
        home.beka(&["transactions", "list", "--limit", "1"])
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn keeps_uncategorized_built_in() {
    let home = Household::new();
    assert_eq!(
        home.fails(&["categories", "rm", "Uncategorized", "--force"]),
        (
            1,
            "Uncategorized is built in, so it can't be deleted.".to_string()
        )
    );
    assert_eq!(
        home.fails(&["categories", "set", "Uncategorized", "--name", "Other"]),
        (
            1,
            "Uncategorized is built in, so it can't be renamed or retyped.".to_string()
        )
    );
}

#[test]
fn stores_paystub_lines_in_cents_and_shows_dollars() {
    let home = Household::new();
    home.beka(&["members", "add", "--name", "Sam"]);
    home.beka(&["jobs", "add", "--member", "Sam", "--employer", "Acme"]);
    let paystub = home.beka(&[
        "paystubs",
        "add",
        "--job",
        "Acme",
        "--date",
        "2026-11-14",
        "--gross",
        "2000",
        "--net",
        "1480.25",
        "--lines",
        r#"[{"name": "Federal income tax", "amount": 212.5, "kind": "tax"}]"#,
    ]);
    assert_eq!(paystub["net"].to_string(), "1480.25");
    assert_eq!(paystub["lines"][0]["amount"].to_string(), "212.50");
    let stored = home.beka(&["sql", "SELECT lines FROM paystubs"]);
    assert!(
        stored[0]["lines"]
            .as_str()
            .unwrap()
            .contains("\"amount_cents\":21250")
    );

    let (code, message) = home.fails(&[
        "paystubs",
        "set",
        "1",
        "--lines",
        r#"[{"name": "Tax", "amount": 5, "kind": "bonus"}]"#,
    ]);
    assert_eq!(code, 2);
    assert!(
        message.contains("tax, pre_tax, post_tax or employer"),
        "{message}"
    );
}

#[test]
fn cards_keep_their_annual_fee_as_a_recurring_payment() {
    let home = Household::new();
    home.beka(&[
        "accounts",
        "add",
        "--name",
        "Travel",
        "--kind",
        "credit_card",
        "--annual-fee",
        "95",
        "--annual-fee-month",
        "3",
    ]);
    let fee = "SELECT name, manual_amount_cents AS cents FROM recurring WHERE card_id = 1";
    assert_eq!(home.beka(&["sql", fee])[0]["cents"], 9500);
    home.beka(&["accounts", "set", "Travel", "--annual-fee", "0"]);
    assert_eq!(home.beka(&["sql", fee]), Value::Array(Vec::new()));
}

#[test]
fn notes_track_when_they_change() {
    let home = Household::new();
    let note = home.beka(&[
        "notes",
        "add",
        "--topic",
        "Insurance",
        "--text",
        "Renews in March.",
    ]);
    assert_eq!(note["created"], note["updated"]);
    let found = home.beka(&["notes", "search", "renews", "march"]);
    assert_eq!(found[0]["topic"], "Insurance");
    let changed = home.beka(&["notes", "set", "Insurance", "--text", "Renews in April."]);
    assert_eq!(changed["text"], "Renews in April.");
    assert!(changed.get("details").is_none());
}

#[test]
fn needs_something_to_change() {
    let home = Household::new();
    home.beka(&["members", "add", "--name", "Sam"]);
    assert_eq!(
        home.fails(&["members", "set", "Sam"]),
        (
            2,
            "Give at least one field to change on the member.".to_string()
        )
    );
    assert_eq!(
        home.fails(&[
            "members",
            "set",
            "Sam",
            "--details",
            "a",
            "--append-details",
            "b"
        ])
        .0,
        2
    );
    assert_eq!(
        home.fails(&["members", "add", "--name", "sam"]),
        (1, "Another member already has that name.".to_string())
    );
}
