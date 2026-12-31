use std::path::PathBuf;

use serde_json::Value;

use crate::cli::{Layout, run};
use crate::error::Result;

pub const ON: &str = "2026-11-06";

pub fn read_json(path: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

pub struct Household {
    dir: tempfile::TempDir,
}

impl Household {
    pub fn missing() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }

    pub fn new() -> Self {
        let household = Self::missing();
        household.run("init");
        household
    }

    pub fn with_checking() -> Self {
        let household = Self::new();
        household.run("accounts add --name Checking --kind checking");
        household
    }

    pub fn sample(parts: &[&str]) -> Self {
        let household = Self::missing();
        for part in parts {
            let commands = std::fs::read_to_string(format!("sample/{part}.txt")).unwrap();
            for command in commands.lines() {
                household.run(command);
            }
        }
        household
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn outcome(&self, command: &str) -> Result<String> {
        let db = self.path("beka.db").display().to_string();
        let words = shlex::split(command).unwrap();
        let args = ["beka".to_string(), "--db".to_string(), db];
        run(
            args.into_iter().chain(words),
            Layout::Compact,
            ON.parse().unwrap(),
            || unreachable!("always given --db"),
        )
    }

    pub fn run(&self, command: &str) -> Value {
        let printed = self.outcome(command);
        serde_json::from_str(&printed.unwrap_or_else(|error| panic!("{command}: {error}"))).unwrap()
    }

    pub fn fail(&self, command: &str) -> (u8, String) {
        let error = self.outcome(command).unwrap_err();
        (error.exit_code(), error.to_string())
    }

    pub fn import(&self, rows: &[&str], on: &str) -> Value {
        let csv = self.path("import.csv");
        let header = "date,merchant,description,amount,category,account";
        std::fs::write(&csv, format!("{header}\n{}\n", rows.join("\n"))).unwrap();
        self.run(&format!("import {} --on {on}", csv.display()))
    }
}
