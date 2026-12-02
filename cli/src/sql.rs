use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::{Connection, ErrorCode};
use serde_json::{Map, Value};

use crate::command::{Command, Field, Handler, Input, Kind};
use crate::constraint;
use crate::db;
use crate::error::{Error, Result};
use crate::present;

const LIMIT: Duration = Duration::from_secs(5);

const INTROSPECTION: &[&str] = &[
    "table_info",
    "table_xinfo",
    "table_list",
    "index_list",
    "index_info",
    "index_xinfo",
    "foreign_key_list",
];

pub fn command() -> Command {
    Command::new(
        "sql",
        "Run a read-only SQL query and get its rows. Money columns end in _cents and hold whole cents.",
        Handler::File(run),
    )
    .keywords(&["query", "select", "database", "report", "raw", "table", "sqlite"])
    .field(Field::positional(
        "query",
        Kind::Words,
        "One SELECT statement. Writes are refused and queries stop after five seconds.",
    ))
}

fn run(path: &Path, input: &Input) -> Result<Value> {
    let conn = db::open_read_only(path)?;
    query(conn, input.text("query").unwrap_or_default(), LIMIT)
}

pub fn query(mut conn: Connection, sql: &str, limit: Duration) -> Result<Value> {
    conn.authorizer(Some(authorize))?;
    let started = Instant::now();
    conn.progress_handler(1000, Some(move || started.elapsed() > limit))?;
    let mut statement = conn.prepare(sql).map_err(|error| explain(&error, limit))?;
    if !statement.readonly() {
        return Err(Error::failed("Only reads are allowed in sql."));
    }
    let names: Vec<String> = statement.column_names().map(String::from).collect();
    let mut rows = statement
        .query([])
        .map_err(|error| explain(&error, limit))?;
    let mut found = Vec::new();
    while let Some(row) = rows.next().map_err(|error| explain(&error, limit))? {
        let mut map = Map::new();
        for (index, name) in names.iter().enumerate() {
            map.insert(name.clone(), present::raw_value(row.get_ref(index)?));
        }
        found.push(Value::Object(map));
    }
    Ok(Value::Array(found))
}

fn authorize(context: AuthContext<'_>) -> Authorization {
    match context.action {
        AuthAction::Select
        | AuthAction::Read { .. }
        | AuthAction::Function { .. }
        | AuthAction::Recursive => Authorization::Allow,
        AuthAction::Pragma { pragma_name, .. } if INTROSPECTION.contains(&pragma_name) => {
            Authorization::Allow
        }
        AuthAction::Pragma {
            pragma_name: "user_version",
            pragma_value: None,
        } => Authorization::Allow,
        _ => Authorization::Deny,
    }
}

fn explain(error: &rusqlite::Error, limit: Duration) -> Error {
    match error.sqlite_error_code() {
        Some(ErrorCode::OperationInterrupted) => Error::failed(format!(
            "The query ran longer than {} seconds and was stopped.",
            limit.as_secs_f64()
        )),
        Some(ErrorCode::AuthorizationForStatementDenied) => {
            Error::failed("Only reads are allowed in sql.")
        }
        _ if matches!(error, rusqlite::Error::MultipleStatement) => {
            Error::usage("Give one statement at a time.")
        }
        _ => Error::failed(constraint::sentence(error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn database() -> (TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("beka.db");
        db::create(&path)
            .unwrap()
            .execute_batch("INSERT INTO members (name) VALUES ('Sam'), ('Alex');")
            .unwrap();
        (dir, path)
    }

    fn ask(path: &Path, sql: &str) -> Result<Value> {
        query(db::open_read_only(path).unwrap(), sql, LIMIT)
    }

    #[test]
    fn returns_rows_as_objects() {
        let (_dir, path) = database();
        let rows = ask(&path, "SELECT id, name FROM members ORDER BY name").unwrap();
        assert_eq!(rows[0]["name"], "Alex");
        assert_eq!(rows[1]["id"], 1);
        let columns = ask(&path, "SELECT name FROM pragma_table_info('members')").unwrap();
        assert_eq!(columns[1]["name"], "name");
    }

    #[test]
    fn refuses_anything_but_reads() {
        let (_dir, path) = database();
        for sql in [
            "INSERT INTO members (name) VALUES ('Jo')",
            "DELETE FROM members",
            "DROP TABLE members",
            "PRAGMA user_version = 9",
            "ATTACH 'other.db' AS other",
            "CREATE TABLE x (y)",
        ] {
            assert!(ask(&path, sql).is_err(), "{sql}");
        }
        assert!(ask(&path, "SELECT 1; DELETE FROM members").is_err());
        assert_eq!(
            ask(&path, "SELECT 1; SELECT 2").unwrap_err(),
            Error::usage("Give one statement at a time.")
        );
        assert_eq!(
            ask(&path, "PRAGMA user_version").unwrap()[0]["user_version"],
            1
        );
        let count = ask(&path, "SELECT count(*) AS n FROM members").unwrap();
        assert_eq!(count[0]["n"], 2);
    }

    #[test]
    fn stops_long_queries() {
        let (_dir, path) = database();
        let endless =
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) SELECT max(i) FROM n";
        let error = query(
            db::open_read_only(&path).unwrap(),
            endless,
            Duration::from_millis(50),
        )
        .unwrap_err();
        assert!(error.message().contains("ran longer than"), "{error}");
    }

    #[test]
    fn needs_an_existing_database() {
        let dir = tempfile::tempdir().unwrap();
        assert!(db::open_read_only(&dir.path().join("missing.db")).is_err());
        assert!(!dir.path().join("missing.db").exists());
    }
}
