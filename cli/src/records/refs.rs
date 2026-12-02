use rusqlite::{Connection, OptionalExtension};

use super::tables;
use crate::error::{Error, Result};

pub fn resolve(conn: &Connection, table: &str, given: &str) -> Result<i64> {
    let Some(spec) = tables::find(table) else {
        return Err(Error::failed(format!("There's no table named {table}.")));
    };
    let given = given.trim();
    if let Ok(id) = given.parse::<i64>() {
        let found: Option<i64> = conn
            .query_row(
                &format!("SELECT id FROM {table} WHERE id = ?1"),
                [id],
                |row| row.get(0),
            )
            .optional()?;
        return found.ok_or_else(|| Error::failed(format!("There's no {} {id}.", spec.singular)));
    }
    let Some(label) = spec.label else {
        return Err(Error::usage(format!(
            "Give a {} by its id; \"{given}\" isn't a number.",
            spec.singular
        )));
    };
    let mut statement = conn.prepare(&format!(
        "SELECT id FROM {table} WHERE {label} = ?1 COLLATE NOCASE ORDER BY id LIMIT 2"
    ))?;
    let ids: Vec<i64> = statement
        .query_map([given], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    match ids.as_slice() {
        [id] => Ok(*id),
        [] => Err(Error::failed(format!(
            "There's no {} with {label} \"{given}\".",
            spec.singular
        ))),
        _ => Err(Error::failed(format!(
            "More than one {} has {label} \"{given}\"; give its id instead.",
            spec.singular
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn finds_records_by_id_or_name() {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO members (name) VALUES ('Sam'), ('Alex');
             INSERT INTO jobs (member_id, employer) VALUES (1, 'Acme'), (2, 'Acme');",
        )
        .unwrap();
        assert_eq!(resolve(&conn, "members", "alex"), Ok(2));
        assert_eq!(resolve(&conn, "members", "1"), Ok(1));
        assert_eq!(
            resolve(&conn, "members", "Jo"),
            Err(Error::failed("There's no member with name \"Jo\"."))
        );
        assert_eq!(
            resolve(&conn, "members", "9"),
            Err(Error::failed("There's no member 9."))
        );
        assert_eq!(
            resolve(&conn, "jobs", "Acme"),
            Err(Error::failed(
                "More than one job has employer \"Acme\"; give its id instead."
            ))
        );
        assert!(matches!(
            resolve(&conn, "transactions", "coffee"),
            Err(Error::Usage(_))
        ));
    }
}
