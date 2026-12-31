use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::money::dollars;

use crate::cli::{Layout, Outcome, run};

pub const ON: &str = "2026-11-06";

pub fn repo_file(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

pub fn read_json(name: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(repo_file(name)).unwrap()).unwrap()
}

pub fn outcome(db: &Path, args: &[&str]) -> Outcome {
    let mut full = vec![
        "beka".to_string(),
        "--db".to_string(),
        db.display().to_string(),
    ];
    full.extend(args.iter().map(ToString::to_string));
    run(full, Layout::Compact, ON.parse().unwrap(), || {
        unreachable!("always given --db")
    })
}

pub fn beka(db: &Path, args: &[&str]) -> Value {
    let outcome = outcome(db, args);
    assert_eq!(outcome.code, 0, "{args:?}: {}", outcome.stderr);
    serde_json::from_str(&outcome.stdout).unwrap()
}

pub fn cents(dollars: &Value) -> i64 {
    crate::money::parse_dollars(&dollars.to_string()).unwrap()
}

pub struct Household {
    _dir: tempfile::TempDir,
    pub db: PathBuf,
}

impl Household {
    pub fn run(&self, args: &[&str]) -> Value {
        beka(&self.db, args)
    }

    pub fn fail(&self, args: &[&str]) -> (i32, String) {
        let outcome = outcome(&self.db, args);
        assert_ne!(outcome.code, 0, "{args:?} succeeded: {}", outcome.stdout);
        (outcome.code, outcome.stderr.trim_end().to_string())
    }

    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let household = Self {
            db: dir.path().join("beka.db"),
            _dir: dir,
        };
        household.run(&["init"]);
        household
    }

    pub fn with_checking() -> Self {
        let household = Self::new();
        household.run(&[
            "accounts", "add", "--name", "Checking", "--kind", "checking",
        ]);
        household
    }

    pub fn csv(&self, rows: &[&str]) -> String {
        let path = self.db.with_file_name(format!("import-{}.csv", rows.len()));
        let mut text = String::from("date,merchant,description,amount,category,account\n");
        for row in rows {
            text.push_str(row);
            text.push('\n');
        }
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    }

    pub fn import(&self, rows: &[&str], on: &str) -> Value {
        let csv = self.csv(rows);
        self.run(&["import", &csv, "--on", on])
    }

    pub fn imported() -> Self {
        let household = Self::new();
        let seed = read_json("sample/seed.json");
        household.add_people_and_accounts(&seed);
        household.add_categories();
        let csv = repo_file("sample/transactions.csv");
        household.run(&["import", csv.to_str().unwrap(), "--on", ON]);
        household
    }

    pub fn whole() -> Self {
        let household = Self::imported();
        household.add_recurring(&read_json("sample/seed.json")["recurring"]);
        household
    }

    pub fn paid() -> Self {
        let household = Self::whole();
        let deposits = household.run(&[
            "transactions",
            "list",
            "--merchant",
            "Brightline Logistics",
            "--limit",
            "1000",
        ]);
        let mut by_date: BTreeMap<String, i64> = BTreeMap::new();
        for deposit in deposits.as_array().unwrap() {
            *by_date
                .entry(text(&deposit["date"]).to_string())
                .or_default() += cents(&deposit["amount"]);
        }
        for (date, net) in by_date {
            household.add_paystub(&date, net);
        }
        household
    }

    fn add_paystub(&self, date: &str, net: i64) {
        let gross = net * 5 / 3;
        let part = |basis_points: i64| gross * basis_points / 10_000;
        let withheld = [
            ("401(k)", part(800), "pre_tax"),
            ("Federal income tax", part(1800), "tax"),
            ("Social Security", part(620), "tax"),
            ("Medicare", part(145), "tax"),
        ];
        let state = gross - net - withheld.iter().map(|line| line.1).sum::<i64>();
        let lines: Vec<Value> = withheld
            .into_iter()
            .chain([
                ("State income tax", state, "tax"),
                ("401(k) match", part(400), "employer"),
            ])
            .map(|(name, amount, kind)| json!({ "name": name, "amount": dollars(amount), "kind": kind }))
            .collect();
        self.run(&[
            "paystubs",
            "add",
            "--job",
            "Brightline Logistics",
            "--date",
            date,
            "--gross",
            &dollars(gross).to_string(),
            "--net",
            &dollars(net).to_string(),
            "--lines",
            &Value::Array(lines).to_string(),
        ]);
    }

    fn add_people_and_accounts(&self, seed: &Value) {
        for member in seed["members"].as_array().unwrap() {
            self.run(&["members", "add", "--name", text(&member["name"])]);
        }
        for account in seed["accounts"].as_array().unwrap() {
            let kind = text(&account["kind"]);
            if matches!(kind, "checking" | "savings") {
                self.add_account(account, kind, &[]);
            }
        }
        for loan in seed["loans"].as_array().unwrap() {
            let terms = &loan["terms"];
            let rate = terms["interestRate"].to_string();
            let minimum = terms["minimumPayment"].to_string();
            self.add_account(
                loan,
                "loan",
                &["--interest-rate", &rate, "--minimum-payment", &minimum],
            );
        }
        for card in seed["cards"].as_array().unwrap() {
            let terms = &card["terms"];
            let fee = terms["annualFee"].to_string();
            let month = terms["annualFeeMonth"].to_string();
            let mut extra = Vec::new();
            if terms["annualFee"].is_number() {
                extra.extend(["--annual-fee", fee.as_str()]);
            }
            if terms["annualFeeMonth"].is_number() {
                extra.extend(["--annual-fee-month", month.as_str()]);
            }
            self.add_account(card, "credit_card", &extra);
        }
        for job in seed["jobs"].as_array().unwrap() {
            self.run(&[
                "jobs",
                "add",
                "--member",
                text(&job["member"]),
                "--employer",
                text(&job["employer"]),
            ]);
        }
    }

    fn add_account(&self, account: &Value, kind: &str, extra: &[&str]) {
        let mut args = vec![
            "accounts",
            "add",
            "--name",
            text(&account["name"]),
            "--kind",
            kind,
        ];
        if let Some(owner) = account["owner"].as_str() {
            args.extend(["--owner", owner]);
        }
        args.extend_from_slice(extra);
        self.run(&args);
    }

    fn add_categories(&self) {
        let types = read_json("fixtures/spending.json")["category_types"].clone();
        for (name, kind) in types.as_object().unwrap() {
            if name != "Uncategorized" {
                self.run(&["categories", "add", "--name", name, "--type", text(kind)]);
            }
        }
    }

    fn add_recurring(&self, recurring: &Value) {
        let candidates = self.run(&["recurring", "detect", "--on", ON]);
        for merchant in recurring["confirmSuggestions"].as_array().unwrap() {
            let candidate = candidates
                .as_array()
                .unwrap()
                .iter()
                .find(|candidate| candidate["merchant"] == *merchant)
                .unwrap_or_else(|| panic!("{merchant} isn't a candidate"));
            let amount = candidate["amount"].to_string();
            self.run(&[
                "recurring",
                "add",
                "--merchant",
                text(merchant),
                "--frequency",
                text(&candidate["frequency"]),
                "--match-mode",
                text(&candidate["match_mode"]),
                "--amount",
                &amount,
            ]);
        }
        for flagged in recurring["flag"].as_array().unwrap() {
            let merchant = text(&flagged["merchant"]);
            let latest = self.run(&[
                "transactions",
                "list",
                "--merchant",
                merchant,
                "--limit",
                "1",
            ]);
            let dollars = crate::money::dollars(-cents(&latest[0]["amount"])).to_string();
            self.run(&[
                "recurring",
                "add",
                "--merchant",
                merchant,
                "--frequency",
                text(&flagged["frequency"]),
                "--match-mode",
                "near",
                "--amount",
                &dollars,
                "--amount-mode",
                "latest",
            ]);
        }
        for manual in recurring["manual"].as_array().unwrap() {
            let amount = manual["manualAmount"].to_string();
            self.run(&[
                "recurring",
                "add",
                "--merchant",
                text(&manual["name"]),
                "--frequency",
                text(&manual["frequency"]),
                "--amount",
                &amount,
                "--anchor",
                text(&manual["anchorDate"]),
                "--category",
                text(&manual["category"]),
            ]);
        }
    }
}

fn text(value: &Value) -> &str {
    value
        .as_str()
        .unwrap_or_else(|| panic!("{value} isn't text"))
}
