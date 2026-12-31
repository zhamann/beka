use serde_json::{Value, json};

use crate::household::{Household, read_json};

const LINKS: &str = r#"sql "SELECT r.name AS payment, t.date, a.name AS account, t.merchant,
  t.description, t.amount_cents FROM transactions t JOIN accounts a ON a.id = t.account_id
  JOIN recurring r ON r.id = t.recurring_id ORDER BY r.name, t.date, t.id""#;

fn assert_shows(household: &Household, cases: &[(&str, &str)]) {
    for (command, name) in cases {
        let expected = read_json(&format!("fixtures/{name}.json"));
        assert_eq!(household.run(command), expected, "{name}: beka {command}");
    }
}

#[test]
fn detects_what_repeats_before_any_payment_is_confirmed() {
    assert_shows(
        &Household::sample(&["household"]),
        &[(
            "recurring detect --on 2026-11-06",
            "detection-before-recurring",
        )],
    );
}

#[test]
fn views_the_sample_household() {
    assert_shows(
        &Household::sample(&["household", "recurring"]),
        &[
            ("recurring detect --on 2026-11-06", "detection"),
            ("recurring --status all --on 2026-11-06", "recurring"),
            (
                "recurring --status all --on 2027-01-31",
                "recurring-overdue",
            ),
            (LINKS, "recurring-links"),
            ("spending --from 2025-10 --on 2026-11-06", "spending"),
        ],
    );
}

#[test]
fn views_the_sample_household_with_its_paystubs() {
    assert_shows(
        &Household::sample(&["household", "recurring", "paystubs"]),
        &[
            ("overview --on 2026-11-06", "overview"),
            ("income --on 2026-11-06", "income"),
        ],
    );
}

#[test]
fn skips_duplicates() {
    let household = Household::sample(&["household", "recurring"]);
    let import = "import fixtures/import-duplicates.csv --on 2026-11-06";
    let expected = read_json("fixtures/import-duplicates.json");
    let preview = household.run(&format!("{import} --dry-run"));
    assert_eq!(preview["result"], expected);
    assert_eq!(household.run(import), expected);
    let again: Value = household.run(import);
    assert_eq!(
        [&again["added"], &again["skipped"]],
        [&json!(0), &json!(10)]
    );
}
