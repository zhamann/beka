use serde_json::{Value, json};

use crate::household::{Household, ON, cents, read_json, repo_file};
use crate::money::share;

fn candidates_in_cents(found: &Value) -> Vec<Value> {
    found
        .as_array()
        .unwrap()
        .iter()
        .map(|candidate| {
            json!({
                "merchant": candidate["merchant"],
                "frequency": candidate["frequency"],
                "match_mode": candidate["match_mode"],
                "reference_amount_cents": cents(&candidate["amount"]),
                "last_date": candidate["last_date"],
                "count": candidate["count"],
            })
        })
        .collect()
}

#[test]
fn detects_the_same_candidates() {
    let expected = read_json("fixtures/recurring-detection.json");
    let imported = Household::imported();
    assert_eq!(
        candidates_in_cents(&imported.run(&["recurring", "detect", "--on", ON])),
        *expected["before_any_recurring"].as_array().unwrap()
    );
    let whole = Household::whole();
    assert_eq!(
        candidates_in_cents(&whole.run(&["recurring", "detect", "--on", ON])),
        *expected["sample_household"].as_array().unwrap()
    );
}

fn linked_transactions(household: &Household, name: &str) -> Value {
    let query = format!(
        "SELECT t.date, a.name AS account, t.merchant, t.description, t.amount_cents
         FROM transactions t JOIN accounts a ON a.id = t.account_id
         JOIN recurring r ON r.id = t.recurring_id
         WHERE r.name = '{}' ORDER BY t.date, t.id",
        name.replace('\'', "''")
    );
    household.run(&["sql", &query])
}

#[test]
fn links_the_same_transactions_with_the_same_settings() {
    let household = Household::whole();
    let payments = household.run(&["recurring", "--status", "all", "--on", ON]);
    let expected = read_json("fixtures/recurring-links.json");
    let expected = expected.as_array().unwrap();
    assert_eq!(payments.as_array().unwrap().len(), expected.len());
    for want in expected {
        let name = want["name"].as_str().unwrap();
        let got = payments
            .as_array()
            .unwrap()
            .iter()
            .find(|payment| payment["name"] == name)
            .unwrap_or_else(|| panic!("no payment {name}"));
        for field in [
            "merchant",
            "frequency",
            "match_mode",
            "amount_mode",
            "card",
            "status",
        ] {
            assert_eq!(got[field], want[field], "{name} {field}");
        }
        if want["card"].is_null() {
            assert_eq!(got["anchor_date"], want["anchor_date"], "{name}");
            let reference =
                (!got["reference_amount"].is_null()).then(|| cents(&got["reference_amount"]));
            assert_eq!(reference, want["reference_amount_cents"].as_i64(), "{name}");
        } else {
            let month = |date: &Value| date.as_str().map(|date| date[4..].to_string());
            assert_eq!(
                month(&got["anchor_date"]),
                month(&want["anchor_date"]),
                "{name}"
            );
        }
        let fallback = want["manual_amount_cents"]
            .as_i64()
            .or(want["reference_amount_cents"].as_i64());
        if got["charges"] == 0 {
            assert_eq!(Some(cents(&got["amount"])), fallback, "{name}");
        }
        assert_eq!(
            linked_transactions(&household, name),
            want["transactions"],
            "{name}"
        );
    }
}

#[test]
fn expects_the_same_charges_on_both_days() {
    let household = Household::whole();
    for day in read_json("fixtures/recurring-status.json")
        .as_array()
        .unwrap()
    {
        let on = day["on"].as_str().unwrap();
        let shown = household.run(&["recurring", "--status", "all", "--on", on]);
        let got: Vec<Value> = shown
            .as_array()
            .unwrap()
            .iter()
            .map(|payment| {
                json!({
                    "name": payment["name"],
                    "merchant": payment["merchant"],
                    "status": payment["status"],
                    "frequency": payment["frequency"],
                    "last_charge": payment["last_charge"],
                    "next_charge": payment["next_charge"],
                    "overdue": payment["overdue"],
                    "amount_cents": cents(&payment["amount"]),
                    "monthly_cents": cents(&payment["monthly"]),
                })
            })
            .collect();
        assert_eq!(got, *day["payments"].as_array().unwrap(), "{on}");
    }
}

fn spent(category: &Value, month: &str, part: &str) -> i64 {
    cents(&category["by_month"][month][part])
}

#[test]
fn spends_the_same_by_month_and_category() {
    let expected = read_json("fixtures/spending.json");
    let household = Household::whole();
    let shown = household.run(&["spending", "--from", "2025-10", "--on", ON]);
    let complete: Vec<String> = expected["complete_months"]
        .as_array()
        .unwrap()
        .iter()
        .map(|month| month.as_str().unwrap().to_string())
        .collect();
    let mut all = complete.clone();
    all.push(expected["current_month"].as_str().unwrap().to_string());
    assert_eq!(shown["months"], json!(all));
    assert_eq!(shown["current_month"], expected["current_month"]);

    let excluding = |category: &Value, month: &str| {
        spent(category, month, "total") - spent(category, month, "recurring")
    };
    let averaged = |values: Vec<i64>| share(values.iter().sum(), values.len() as i64);
    for (variant, part) in [
        ("including_recurring", true),
        ("excluding_recurring", false),
    ] {
        let want = &expected[variant];
        let amount = |category: &Value, month: &str| {
            if part {
                spent(category, month, "total")
            } else {
                excluding(category, month)
            }
        };
        let mut names = Vec::new();
        for category in shown["categories"].as_array().unwrap() {
            let by_month: serde_json::Map<String, Value> = all
                .iter()
                .map(|month| (month.clone(), json!(amount(category, month))))
                .collect();
            if by_month.values().all(|cents| *cents == json!(0)) {
                continue;
            }
            names.push(category["name"].clone());
            let found = want["categories"]
                .as_array()
                .unwrap()
                .iter()
                .find(|wanted| wanted["name"] == category["name"])
                .unwrap_or_else(|| panic!("{variant}: {} isn't expected", category["name"]));
            assert_eq!(
                Value::Object(by_month),
                found["by_month_cents"],
                "{variant}"
            );
            let average = averaged(
                complete
                    .iter()
                    .map(|month| amount(category, month))
                    .collect(),
            );
            assert_eq!(json!(average), found["average_cents"], "{variant}");
        }
        let mut expected_names: Vec<Value> = want["categories"]
            .as_array()
            .unwrap()
            .iter()
            .map(|category| category["name"].clone())
            .collect();
        expected_names.sort_by_key(ToString::to_string);
        names.sort_by_key(ToString::to_string);
        assert_eq!(names, expected_names, "{variant}");
        for month in &all {
            let total = if part {
                spent(&shown["totals"], month, "total")
            } else {
                excluding(&shown["totals"], month)
            };
            assert_eq!(
                json!(total),
                want["totals_cents"][month],
                "{variant} {month}"
            );
        }
    }
    assert_eq!(
        json!(cents(&shown["totals"]["average"]["total"])),
        expected["including_recurring"]["average_cents"]
    );
}

#[test]
fn skips_the_same_duplicates() {
    let expected = read_json("fixtures/import-duplicates.json");
    let household = Household::whole();
    let csv = repo_file("fixtures/import-duplicates.csv");
    let csv = csv.to_str().unwrap();
    let skipped_lines = |result: &Value| -> Vec<Value> {
        result["skipped_duplicates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["line"].clone())
            .collect()
    };
    let expected_lines: Vec<Value> = expected["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["decision"] == "skip")
        .map(|row| row["line"].clone())
        .collect();
    let preview = household.run(&["import", csv, "--on", ON, "--dry-run"]);
    let imported = household.run(&["import", csv, "--on", ON]);
    for result in [&preview["result"], &imported] {
        assert_eq!(result["added"], expected["added"]);
        assert_eq!(result["skipped"], expected["skipped"]);
        assert_eq!(skipped_lines(result), expected_lines);
    }
    let again = household.run(&["import", csv, "--on", ON]);
    assert_eq!(
        (again["added"].clone(), again["skipped"].clone()),
        (json!(0), json!(10))
    );
}
