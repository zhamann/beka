use serde_json::Value;

use crate::household::Household;

#[test]
fn adds_changes_finds_and_removes_records() {
    let household = Household::new();
    household.run("members add --name Sam");
    let account = household.run("accounts add --name Everyday --kind checking --owner sam");
    assert_eq!(account["owner_id"], 1);

    let changed =
        household.run("accounts set everyday --details 'Joint since 2020' --archived true");
    assert_eq!(changed["archived"], true);
    let appended = household.run("accounts set 1 --append-details Fee-free");
    assert_eq!(appended["details"], "Joint since 2020\n\nFee-free");
    let cleared = household.run("accounts set 1 --owner ''");
    assert_eq!(cleared["owner_id"], Value::Null);

    assert_eq!(household.run("accounts get Everyday")["id"], 1);
    assert_eq!(
        household
            .run("accounts list --kind checking")
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        household.run("accounts list --kind loan"),
        Value::Array(Vec::new())
    );

    let removed = household.run("accounts rm Everyday --force");
    assert_eq!(removed["deleted"]["name"], "Everyday");
    assert_eq!(
        household.fail("accounts get 1"),
        (1, "There's no account 1.".to_string())
    );
}

#[test]
fn transactions_default_to_uncategorized_and_filter_by_date() {
    let household = Household::new();
    household.run("accounts add --name Everyday --kind checking");
    household.run("categories add --name Groceries --type spending");
    for (date, merchant, amount) in [
        ("2026-10-03", "Corner Market", "-42.10"),
        ("2026-11-04", "Corner Market", "-18"),
        ("2026-11-20", "Paycheck", "1500"),
    ] {
        household.run(&format!("transactions add --date {date} --account Everyday --merchant '{merchant}' --amount {amount}"));
    }
    let november = household.run("transactions list --from 2026-11-01 --to 2026-11-30");
    let amounts: Vec<String> = november
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["amount"].to_string())
        .collect();
    assert_eq!(amounts, ["1500.00", "-18.00"]);
    assert_eq!(november[0]["category_id"], 1);

    let moved = household.run("transactions set 1 --category groceries");
    assert_eq!(moved["category_id"], 2);
    assert_eq!(
        household.fail("categories rm Groceries --force"),
        (
            1,
            "Category 2 is still used by 1 transaction; move or remove those first.".to_string()
        )
    );
    assert_eq!(
        household
            .run("transactions list --limit 1")
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn keeps_uncategorized_built_in() {
    let household = Household::new();
    assert_eq!(
        household.fail("categories rm Uncategorized --force"),
        (
            1,
            "Uncategorized is built in, so it can't be deleted.".to_string()
        )
    );
    assert_eq!(
        household.fail("categories set Uncategorized --name Other"),
        (
            1,
            "Uncategorized is built in, so it can't be renamed or retyped.".to_string()
        )
    );
}

#[test]
fn stores_paystub_lines_in_cents_and_shows_dollars() {
    let household = Household::new();
    household.run("members add --name Sam");
    household.run("jobs add --member Sam --employer Acme");
    let paystub = household.run(r#"paystubs add --job Acme --date 2026-11-14 --gross 2000 --net 1480.25 --lines '[{"name": "Federal income tax", "amount": 212.5, "kind": "tax"}]'"#);
    assert_eq!(paystub["net"].to_string(), "1480.25");
    assert_eq!(paystub["lines"][0]["amount"].to_string(), "212.50");
    let stored = household.run("sql 'SELECT lines FROM paystubs'");
    assert!(
        stored[0]["lines"]
            .as_str()
            .unwrap()
            .contains("\"amount_cents\":21250")
    );

    let (code, message) = household
        .fail(r#"paystubs set 1 --lines '[{"name": "Tax", "amount": 5, "kind": "bonus"}]'"#);
    assert_eq!(code, 2);
    assert!(
        message.contains("tax, pre_tax, post_tax or employer"),
        "{message}"
    );
}

#[test]
fn cards_keep_their_annual_fee_as_a_recurring_payment() {
    let household = Household::new();
    household
        .run("accounts add --name Travel --kind credit_card --annual-fee 95 --annual-fee-month 3");
    let fee = "SELECT name, manual_amount_cents AS cents FROM recurring WHERE card_id = 1";
    assert_eq!(household.run(&format!("sql {fee}"))[0]["cents"], 9500);
    household.run("accounts set Travel --annual-fee 0");
    assert_eq!(
        household.run(&format!("sql {fee}")),
        Value::Array(Vec::new())
    );
}

#[test]
fn notes_track_when_they_change() {
    let household = Household::new();
    let note = household.run("notes add --topic Insurance --text 'Renews in March.'");
    assert_eq!(note["created"], note["updated"]);
    let found = household.run("notes search renews march");
    assert_eq!(found[0]["topic"], "Insurance");
    rusqlite::Connection::open(household.path("beka.db"))
        .unwrap()
        .execute("UPDATE notes SET updated = '2026-01-01T00:00:00Z'", [])
        .unwrap();
    let changed = household.run("notes set Insurance --text 'Renews in April.'");
    assert!(changed["updated"].as_str().unwrap() > "2026-01-01T00:00:00Z");
    assert_eq!(changed["text"], "Renews in April.");
    assert!(changed.get("details").is_none());
}

#[test]
fn needs_something_to_change() {
    let household = Household::new();
    household.run("members add --name Sam");
    assert_eq!(
        household.fail("members set Sam"),
        (
            2,
            "Give at least one field to change on the member.".to_string()
        )
    );
    assert_eq!(
        household
            .fail("members set Sam --details a --append-details b")
            .0,
        2
    );
    assert_eq!(
        household.fail("members add --name sam"),
        (1, "Another member already has that name.".to_string())
    );
}
