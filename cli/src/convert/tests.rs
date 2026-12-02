use std::path::{Path, PathBuf};

use rusqlite::Connection;
use rusqlite::config::DbConfig;
use serde_json::{Value, json};

use super::convert;
use super::source::sidecar;

const SAMPLE: &str = include_str!("../../../fixtures/v0-sample.sql");

fn sample(dir: &Path) -> PathBuf {
    let old = dir.join("old.db");
    Connection::open(&old)
        .unwrap()
        .execute_batch(SAMPLE)
        .unwrap();
    old
}

fn change(old: &Path, sql: &str) {
    Connection::open(old).unwrap().execute_batch(sql).unwrap();
}

fn failure(old: &Path, to: &Path) -> String {
    convert(old, to, false).unwrap_err().message().to_string()
}

fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let bytes = if path.is_file() {
                std::fs::read(&path).unwrap()
            } else {
                Vec::new()
            };
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                bytes,
            )
        })
        .collect();
    files.sort();
    files
}

fn names(dir: &Path) -> Vec<String> {
    files(dir).into_iter().map(|(name, _)| name).collect()
}

fn text(conn: &Connection, sql: &str) -> String {
    conn.query_row(sql, [], |row| row.get(0)).unwrap()
}

fn rows(conn: &Connection, sql: &str) -> Vec<Vec<Value>> {
    let mut statement = conn.prepare(sql).unwrap();
    let width = statement.column_count();
    statement
        .query_map([], |row| {
            (0..width)
                .map(|index| {
                    Ok(match row.get_ref(index)? {
                        rusqlite::types::ValueRef::Null => Value::Null,
                        rusqlite::types::ValueRef::Integer(number) => json!(number),
                        rusqlite::types::ValueRef::Real(number) => json!(number),
                        other => json!(other.as_str()?),
                    })
                })
                .collect()
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

fn open(path: &Path) -> Connection {
    Connection::open(path).unwrap()
}

#[test]
fn converts_the_sample_household() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    let before = files(dir.path());
    let to = dir.path().join("new.db");

    let summary = convert(&old, &to, false).unwrap();

    assert_eq!(
        summary["counts"],
        json!({
            "members": 2, "accounts": 8, "categories": 31, "imports": 4, "recurring": 13,
            "transactions": 534, "jobs": 2, "paystubs": 0, "notes": 6
        })
    );
    assert_eq!(summary["dry_run"], false);
    let moved: Vec<&str> = summary["moved"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["what"].as_str().unwrap())
        .collect();
    for what in [
        "member birth years",
        "account balances",
        "loan types, due days, original amounts and escrow",
        "card rewards, bonuses, credits and terms",
        "brokerage, retirement, HSA and asset accounts",
        "imports that spanned several accounts, split into one import per account",
        "other income",
    ] {
        assert!(moved.contains(&what), "{what} in {moved:?}");
    }
    let dropped: Vec<&str> = summary["dropped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["what"].as_str().unwrap())
        .collect();
    for what in [
        "category colors",
        "activity log entries",
        "stored recurring suggestions",
    ] {
        assert!(dropped.contains(&what), "{what} in {dropped:?}");
    }
    assert!(!summary.to_string().contains("Brightline"));

    let mut after = files(dir.path());
    after.retain(|(name, _)| name != "new.db");
    assert_eq!(after, before);

    let new = open(&to);
    let details = |id: i64| {
        text(
            &new,
            &format!("SELECT details FROM accounts WHERE id = {id}"),
        )
    };
    for (id, expected) in [
        (1, "Balance $6,240.18 as of 2026-11-01."),
        (1, "Institution: First Community Bank."),
        (1, "Account number ends in 1042."),
        (2, "Subtype: High-yield savings."),
        (8, "Loan type: mortgage."),
        (8, "Payment due on day 1 of each month."),
        (8, "Original amount: $304,000.00."),
        (
            8,
            "Escrow: $512.40 of each payment goes to taxes and insurance.",
        ),
        (8, "Balance owed $287,412.90 as of 2026-11-01."),
        (
            11,
            "Earns 1x points on everything else, each point worth 1.25 cents.",
        ),
        (
            11,
            "Bonus: 3x points on Online shopping (Online groceries only).",
        ),
        (11, "Credit: Hotel credit, worth $50.00 a year."),
        (
            12,
            "Bonus: 6% cash back on Groceries, up to $6,000.00 of spending a year.",
        ),
        (13, "Earns 2% cash back on everything else."),
        (13, "APR: 24.49%."),
        (13, "Charges a foreign transaction fee."),
    ] {
        assert!(
            details(id).contains(expected),
            "{expected} in {}",
            details(id)
        );
    }
    assert_eq!(
        rows(
            &new,
            "SELECT id, kind, interest_rate, minimum_payment_cents, annual_fee_cents, annual_fee_month
             FROM accounts WHERE id IN (8, 9, 11, 13) ORDER BY id"
        ),
        [
            vec![json!(8), json!("loan"), json!(6.125), json!(164518), Value::Null, Value::Null],
            vec![json!(9), json!("loan"), json!(5.49), json!(41200), Value::Null, Value::Null],
            vec![json!(11), json!("credit_card"), Value::Null, Value::Null, json!(9500), json!(4)],
            vec![json!(13), json!("credit_card"), Value::Null, Value::Null, json!(0), Value::Null],
        ]
    );
    assert_eq!(
        text(&new, "SELECT details FROM members WHERE id = 1"),
        "Born in 1988."
    );

    let note = |topic: &str| {
        text(
            &new,
            &format!("SELECT text FROM notes WHERE topic = '{topic}'"),
        )
    };
    let retirement = note("Alex''s 401(k)");
    for expected in [
        "Retirement account: 401(k).",
        "Institution: Fidelity.",
        "Owner: Alex.",
        "Balance $84,210.55 as of 2026-10-31.",
    ] {
        assert!(retirement.contains(expected), "{expected} in {retirement}");
    }
    let rental = note("Other income: Rental income");
    for expected in [
        "Alex receives $950.00 monthly, on day 1.",
        "Paydays on a weekend or holiday move to the business day after.",
        "Taxable.",
        "Deposited to Joint Checking.",
    ] {
        assert!(rental.contains(expected), "{expected} in {rental}");
    }

    let job = text(&new, "SELECT details FROM jobs WHERE id = 1");
    for expected in [
        "Pay: salary of $88,000.00 a year.",
        "Paid twice a month, on days 15 and 31.",
        "Paydays on a weekend or holiday move to the business day before.",
        "Form W-4: married filing jointly, multiple jobs checked, dependents $2,200.00",
        "State tax: 4.25% of pay.",
        "Deduction: 401(k) (Traditional 401(k)), 8% of pay, taken before income tax, also from bonuses.",
        "Employer contribution: 401(k) match (Retirement match), 4% of pay.",
        "Bonus: 5% of yearly pay, yearly, on March 15, paid separately.",
        "Split: $150.00 of each paycheck goes to High-Yield Savings.",
    ] {
        assert!(job.contains(expected), "{expected} in {job}");
    }
    assert_eq!(
        rows(
            &new,
            "SELECT member_id, deposit_account_id FROM jobs ORDER BY id"
        ),
        [vec![json!(1), json!(1)], vec![json!(2), json!(1)]]
    );

    assert_eq!(
        rows(
            &new,
            "SELECT id, name, builtin FROM categories WHERE builtin = 1"
        ),
        [vec![json!(31), json!("Uncategorized"), json!(1)]]
    );
    assert_eq!(
        rows(
            &new,
            "SELECT count(*), sum(added), sum(skipped), count(DISTINCT account_id) FROM imports"
        ),
        [vec![json!(4), json!(534), json!(0), json!(4)]]
    );
    assert_eq!(
        rows(
            &new,
            "SELECT count(*) FROM transactions AS t JOIN imports AS i ON i.id = t.import_id
             WHERE i.account_id = t.account_id"
        ),
        [vec![json!(534)]]
    );
    assert_eq!(
        rows(
            &new,
            "SELECT table_name, row_id, action, json_extract(after, '$.counts.transactions')
             FROM activity"
        ),
        [vec![
            json!("database"),
            json!(0),
            json!("insert"),
            json!(534)
        ]]
    );
    assert_eq!(
        rows(&new, "PRAGMA foreign_key_check"),
        Vec::<Vec<Value>>::new()
    );
    assert_eq!(rows(&new, "PRAGMA integrity_check"), [vec![json!("ok")]]);
}

#[test]
fn keeps_every_total_and_recurring_link() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    let to = dir.path().join("new.db");
    convert(&old, &to, false).unwrap();
    let (old, new) = (open(&old), open(&to));

    let totals = "SELECT substr(t.date, 1, 7), c.name, c.type, sum(t.{amount}), count(*)
        FROM transactions AS t JOIN categories AS c ON c.id = t.category_id
        GROUP BY 1, 2, 3 ORDER BY 1, 2";
    assert_eq!(
        rows(&old, &totals.replace("{amount}", "amount")),
        rows(&new, &totals.replace("{amount}", "amount_cents"))
    );

    let links = "SELECT t.id, t.recurring_id, t.not_recurring, r.merchant, r.name, r.status
        FROM transactions AS t LEFT JOIN recurring AS r ON r.id = t.recurring_id ORDER BY t.id";
    let old_links = rows(&old, links);
    assert!(old_links.iter().any(|row| row[1] != Value::Null));
    assert_eq!(old_links, rows(&new, links));

    let recurring = "SELECT id, merchant, name, frequency, match_mode, amount_mode, anchor_date,
        category_id, account_id, card_id, status, checked_at, created_at
        FROM recurring WHERE status <> 'suggested' ORDER BY id";
    assert_eq!(rows(&old, recurring), rows(&new, recurring));
}

#[test]
fn carries_details_the_sample_lacks() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    change(
        &old,
        "UPDATE transactions SET notes = 'Split with Sam' WHERE id = 7;
         UPDATE transactions SET notes = '  ' WHERE id = 8;
         UPDATE transactions SET not_recurring = 1 WHERE id = 9;
         UPDATE transactions SET recurring_id = 12 WHERE id = 10;
         UPDATE recurring SET status = 'dismissed' WHERE id = 3;
         UPDATE recurring SET status = 'ended', account_id = 6 WHERE id = 4;
         UPDATE categories SET hidden = 1 WHERE name IN ('Legal', 'Business');
         UPDATE accounts SET notes = 'Autopay from checking.', archived_at = '2026-05-02T10:00:00.000Z'
           WHERE id = 9;
         INSERT INTO balances (account_id, amount, as_of, recorded_at)
           VALUES (1, 500000, '2026-10-01', '2026-10-01T00:00:00.000Z');
         INSERT INTO card_bonuses (card_id, reward_category_id, rate, year, quarter)
           VALUES (13, 3, 5.0, 2026, 4);
         INSERT INTO imports (imported_at, actor, file_name, added, skipped)
           VALUES ('2026-01-05T00:00:00.000Z', 'agent', 'january.csv', 3, 1);
         INSERT INTO agent_keys (name, hash, created_at) VALUES ('Laptop', 'x', '2026-01-01');
         INSERT INTO settings (key, value) VALUES ('freshness', '{}');",
    );
    let to = dir.path().join("new.db");
    let summary = convert(&old, &to, false).unwrap();
    let new = open(&to);

    let notes = text(
        &new,
        "SELECT text FROM notes WHERE topic = 'Transaction notes'",
    );
    assert!(
        notes.ends_with("\n\nTransaction 7: Split with Sam"),
        "{notes}"
    );
    assert_eq!(
        text(
            &new,
            "SELECT text FROM notes WHERE topic = 'Hidden categories'"
        ),
        "The web app hid Business and Legal from its category lists."
    );
    assert!(
        text(
            &new,
            "SELECT text FROM notes WHERE topic = 'Imports with no transactions'"
        )
        .contains("Import 2 of january.csv on 2026-01-05T00:00:00.000Z: 3 added, 1 skipped.")
    );
    assert!(
        text(&new, "SELECT text FROM notes WHERE topic = 'Home'")
            .contains("is charged to this account.")
    );
    let car = text(&new, "SELECT details FROM accounts WHERE id = 9");
    assert!(
        car.ends_with("Archived on 2026-05-02.\n\nAutopay from checking."),
        "{car}"
    );
    assert!(
        text(&new, "SELECT details FROM accounts WHERE id = 1")
            .contains("Earlier balances: $5,000.00 on 2026-10-01.")
    );
    assert!(
        text(&new, "SELECT details FROM accounts WHERE id = 13")
            .contains("Bonus: 5% cash back on Gas, only in Q4 2026.")
    );
    assert_eq!(
        rows(
            &new,
            "SELECT id, recurring_id, not_recurring FROM transactions WHERE id IN (9, 10) ORDER BY id"
        )[1],
        [json!(10), Value::Null, json!(0)]
    );
    assert_eq!(
        rows(
            &new,
            "SELECT status, account_id FROM recurring WHERE id IN (3, 4) ORDER BY id"
        ),
        [
            vec![json!("dismissed"), Value::Null],
            vec![json!("ended"), Value::Null]
        ]
    );
    assert_eq!(
        text(
            &new,
            "SELECT count(*) || '' FROM accounts WHERE archived = 1"
        ),
        "1"
    );
    assert!(summary["dropped"].to_string().contains("agent keys"));
    assert!(
        summary["dropped"]
            .to_string()
            .contains("freshness settings")
    );
    assert!(summary["moved"].to_string().contains("transaction notes"));
}

#[test]
fn refuses_accounts_beka_no_longer_tracks_when_they_have_transactions() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    change(&old, "UPDATE transactions SET account_id = 5 WHERE id = 1;");
    let to = dir.path().join("new.db");
    assert_eq!(
        failure(&old, &to),
        "Beka tracks only checking, savings, credit card and loan accounts, but Sam's HSA (an HSA) has 1 transaction. In the web app, change its kind to checking or savings, or move the transactions to another account, then convert again."
    );
    assert_eq!(names(dir.path()), ["old.db"]);
}

#[test]
fn never_overwrites() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    let to = dir.path().join("new.db");
    for taken in [to.clone(), sidecar(&to, "-wal")] {
        std::fs::write(&taken, "mine").unwrap();
        assert_eq!(
            failure(&old, &to),
            format!(
                "{} already exists, and beka convert never overwrites. Choose a new path for --to.",
                taken.display()
            )
        );
        assert_eq!(std::fs::read(&taken).unwrap(), b"mine");
        std::fs::remove_file(&taken).unwrap();
    }
    assert_eq!(names(dir.path()), ["old.db"]);
}

#[test]
fn reads_only_the_web_apps_last_schema() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    let to = dir.path().join("new.db");
    change(&old, "PRAGMA user_version = 8;");
    assert_eq!(
        failure(&old, &to),
        format!(
            "{} is at schema version 8, but beka convert reads only version 9, the web app's last. Open it with the latest web app once, then convert again.",
            old.display()
        )
    );
    change(&old, "PRAGMA user_version = 0;");
    let not_beka = format!("{} isn't a database from the Beka web app.", old.display());
    assert_eq!(failure(&old, &to), not_beka);
    let text_file = dir.path().join("notes.txt");
    std::fs::write(&text_file, "not a database at all").unwrap();
    assert_eq!(
        failure(&text_file, &to),
        format!(
            "{} isn't a database from the Beka web app.",
            text_file.display()
        )
    );
    assert_eq!(
        failure(&dir.path().join("missing.db"), &to),
        format!(
            "No database at {}.",
            dir.path().join("missing.db").display()
        )
    );
    assert_eq!(names(dir.path()), ["notes.txt", "old.db"]);
}

#[test]
fn dry_run_keeps_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    let before = files(dir.path());
    let summary = convert(&old, &dir.path().join("new.db"), true).unwrap();
    assert_eq!(summary["dry_run"], true);
    assert_eq!(summary["counts"]["transactions"], 534);
    assert_eq!(files(dir.path()), before);
}

fn wal_writer(old: &Path) -> Connection {
    let conn = open(old);
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;")
        .unwrap();
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
        .unwrap();
    conn
}

#[test]
fn reads_changes_still_in_the_write_ahead_log_without_touching_it() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    let writer = wal_writer(&old);
    writer
        .execute_batch(
            "INSERT INTO transactions (date, account_id, merchant, description, amount, category_id)
             VALUES ('2026-11-20', 1, 'Corner Bakery', 'CORNER BAKERY', -1250, 7);",
        )
        .unwrap();
    drop(writer);
    assert!(sidecar(&old, "-wal").exists() && sidecar(&old, "-shm").exists());
    let before = files(dir.path());
    let to = dir.path().join("new.db");

    let summary = convert(&old, &to, false).unwrap();

    assert_eq!(summary["counts"]["transactions"], 535);
    assert_eq!(
        text(
            &open(&to),
            "SELECT merchant FROM transactions WHERE date = '2026-11-20'"
        ),
        "Corner Bakery"
    );
    let mut after = files(dir.path());
    after.retain(|(name, _)| name != "new.db");
    assert_eq!(after, before);
}

#[test]
fn leaves_a_resting_write_ahead_log_database_alone() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    open(&old)
        .execute_batch("PRAGMA journal_mode = WAL;")
        .unwrap();
    let before = files(dir.path());
    assert_eq!(names(dir.path()), ["old.db"]);
    let to = dir.path().join("new.db");

    convert(&old, &to, false).unwrap();

    let mut after = files(dir.path());
    after.retain(|(name, _)| name != "new.db");
    assert_eq!(after, before);
}

#[test]
fn refuses_a_source_with_an_unfinished_journal() {
    let dir = tempfile::tempdir().unwrap();
    let old = sample(dir.path());
    std::fs::write(sidecar(&old, "-journal"), "").unwrap();
    assert!(failure(&old, &dir.path().join("new.db")).contains("unfinished write"));
    assert_eq!(names(dir.path()), ["old.db", "old.db-journal"]);
}
