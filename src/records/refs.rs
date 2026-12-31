use rusqlite::{Connection, OptionalExtension};

use super::Table;
use crate::error::{Error, Result};

pub fn resolve(conn: &Connection, table: &Table, given: &str) -> Result<i64> {
    let Table { name, singular, .. } = table;
    let given = given.trim();
    if let Ok(id) = given.parse::<i64>() {
        let found: Option<i64> = conn
            .query_row(
                &format!("SELECT id FROM {name} WHERE id = ?1"),
                [id],
                |row| row.get(0),
            )
            .optional()?;
        return found.ok_or_else(|| Error::failed(format!("There's no {singular} {id}.")));
    }
    let Some(label) = table.label else {
        return Err(Error::usage(format!(
            "Give a {singular} by its id; \"{given}\" isn't a number."
        )));
    };
    let mut statement = conn.prepare(&format!(
        "SELECT id FROM {name} WHERE {label} = ?1 COLLATE NOCASE ORDER BY id LIMIT 2"
    ))?;
    let ids: Vec<i64> = statement
        .query_map([given], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    match ids.as_slice() {
        [id] => Ok(*id),
        [] => Err(Error::failed(format!(
            "There's no {singular} with {label} \"{given}\"."
        ))),
        _ => Err(Error::failed(format!(
            "More than one {singular} has {label} \"{given}\"; give its id instead."
        ))),
    }
}

pub fn resolve_all(conn: &Connection, table: &Table, given: &str) -> Result<Vec<i64>> {
    given
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|word| !word.is_empty())
        .map(|word| resolve(conn, table, word))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::records::tables::{JOBS, MEMBERS, TRANSACTIONS};

    #[test]
    fn finds_records_by_id_or_name() {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO members (name) VALUES ('Sam'), ('Alex');
             INSERT INTO jobs (member_id, employer) VALUES (1, 'Acme'), (2, 'Acme');",
        )
        .unwrap();
        assert_eq!(resolve(&conn, &MEMBERS, "alex"), Ok(2));
        assert_eq!(resolve(&conn, &MEMBERS, "1"), Ok(1));
        assert_eq!(
            resolve(&conn, &MEMBERS, "Jo"),
            Err(Error::failed("There's no member with name \"Jo\"."))
        );
        assert_eq!(
            resolve(&conn, &MEMBERS, "9"),
            Err(Error::failed("There's no member 9."))
        );
        assert_eq!(
            resolve(&conn, &JOBS, "Acme"),
            Err(Error::failed(
                "More than one job has employer \"Acme\"; give its id instead."
            ))
        );
        assert!(matches!(
            resolve(&conn, &TRANSACTIONS, "coffee"),
            Err(Error::Usage(_))
        ));
    }
}
