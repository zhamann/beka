use rusqlite::Connection;
use serde_json::{Value, json};

use crate::present;

const ACTIONS: [(&str, &str, &str, &str); 3] = [
    ("insert", "INSERT", "NULL", "NEW"),
    ("update", "UPDATE", "OLD", "NEW"),
    ("delete", "DELETE", "OLD", "NULL"),
];

pub fn install_triggers(conn: &Connection) -> rusqlite::Result<()> {
    remove_triggers(conn)?;
    for table in names(
        conn,
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' AND name <> 'activity'",
    )? {
        let columns = names(
            conn,
            &format!("SELECT name FROM pragma_table_info('{table}')"),
        )?;
        for (action, event, before, after) in ACTIONS {
            let row = if before == "OLD" { "OLD" } else { "NEW" };
            conn.execute_batch(&format!(
                "CREATE TRIGGER \"activity_{table}_{action}\" AFTER {event} ON \"{table}\" BEGIN
                   INSERT INTO activity (at, table_name, row_id, action, before, after)
                   VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), '{table}', {row}.id, '{action}', {}, {});
                 END;",
                snapshot(before, &columns),
                snapshot(after, &columns),
            ))?;
        }
    }
    Ok(())
}

pub fn remove_triggers(conn: &Connection) -> rusqlite::Result<()> {
    for name in names(
        conn,
        "SELECT name FROM sqlite_schema WHERE type = 'trigger' AND name LIKE 'activity\\_%' ESCAPE '\\'",
    )? {
        conn.execute_batch(&format!("DROP TRIGGER \"{name}\";"))?;
    }
    Ok(())
}

fn snapshot(row: &str, columns: &[String]) -> String {
    if row == "NULL" {
        return "NULL".to_string();
    }
    let pairs: Vec<String> = columns
        .iter()
        .map(|column| format!("'{column}', {row}.\"{column}\""))
        .collect();
    format!("json_object({})", pairs.join(", "))
}

fn names(conn: &Connection, sql: &str) -> rusqlite::Result<Vec<String>> {
    let mut statement = conn.prepare(sql)?;
    let rows = statement.query_map([], |row| row.get(0))?;
    rows.collect()
}

pub fn last_id(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row("SELECT coalesce(max(id), 0) FROM activity", [], |row| {
        row.get(0)
    })
}

pub fn since(conn: &Connection, id: i64) -> rusqlite::Result<Vec<Value>> {
    let mut statement = conn.prepare(
        "SELECT table_name, row_id, action, before, after FROM activity WHERE id > ?1 ORDER BY id",
    )?;
    let rows = statement.query_map([id], |row| {
        let before: Option<String> = row.get(3)?;
        let after: Option<String> = row.get(4)?;
        Ok(json!({
            "table": row.get::<_, String>(0)?,
            "id": row.get::<_, i64>(1)?,
            "action": row.get::<_, String>(2)?,
            "before": parse(before),
            "after": parse(after),
        }))
    })?;
    rows.collect()
}

fn parse(row: Option<String>) -> Value {
    match row.and_then(|text| serde_json::from_str::<Value>(&text).ok()) {
        Some(Value::Object(map)) => present::record(map),
        _ => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn logs_every_change_with_its_rows() {
        let conn = db::open_in_memory().unwrap();
        let start = last_id(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO members (name) VALUES ('Sam');
             UPDATE members SET details = 'Runs the budget' WHERE name = 'Sam';
             DELETE FROM members WHERE name = 'Sam';",
        )
        .unwrap();
        let changes = since(&conn, start).unwrap();
        let actions: Vec<&str> = changes
            .iter()
            .map(|change| change["action"].as_str().unwrap())
            .collect();
        assert_eq!(actions, ["insert", "update", "delete"]);
        assert_eq!(changes[0]["before"], Value::Null);
        assert_eq!(changes[0]["after"]["name"], "Sam");
        assert_eq!(changes[1]["before"]["details"], "");
        assert_eq!(changes[1]["after"]["details"], "Runs the budget");
        assert_eq!(changes[2]["after"], Value::Null);
        assert_eq!(changes[2]["table"], "members");
    }

    #[test]
    fn covers_every_table_but_its_own() {
        let conn = db::open_in_memory().unwrap();
        let uncovered: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_schema AS t
                 WHERE t.type = 'table' AND t.name NOT IN ('activity', 'sqlite_sequence')
                   AND (SELECT count(*) FROM sqlite_schema AS g
                        WHERE g.type = 'trigger' AND g.tbl_name = t.name AND g.name LIKE 'activity_%') <> 3",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(uncovered, 0);
    }

    #[test]
    fn shows_money_as_dollars() {
        let conn = db::open_in_memory().unwrap();
        let start = last_id(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO accounts (name, kind, annual_fee_cents) VALUES ('Card', 'credit_card', 9500);",
        )
        .unwrap();
        let changes = since(&conn, start).unwrap();
        assert_eq!(changes[0]["after"]["annual_fee"].to_string(), "95.00");
        assert_eq!(changes[0]["after"]["archived"], false);
    }
}
