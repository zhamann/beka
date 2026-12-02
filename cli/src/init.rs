use std::path::Path;

use serde_json::{Value, json};

use crate::command::{Command, Handler, Input};
use crate::db;
use crate::error::Result;

pub fn command() -> Command {
    Command::new(
        "init",
        "Create the database, or bring an existing one up to date. Every other command needs it to exist first.",
        Handler::File(run),
    )
    .keywords(&[
        "create", "initialize", "setup", "start", "new", "database", "migrate", "upgrade", "begin",
    ])
}

fn run(path: &Path, _input: &Input) -> Result<Value> {
    let created = !path.is_file();
    let conn = db::create(path)?;
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    Ok(json!({
        "database": path.display().to_string(),
        "created": created,
        "schema_version": version,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn creates_once_then_reports_the_existing_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new").join("beka.db");
        let input = Input(BTreeMap::new());
        let first = run(&path, &input).unwrap();
        assert_eq!(first["created"], true);
        assert_eq!(first["schema_version"], 1);
        assert!(path.is_file());
        assert_eq!(run(&path, &input).unwrap()["created"], false);
    }
}
