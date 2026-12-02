use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use crate::activity;
use crate::error::{Error, Result};

const MIGRATIONS: &[&str] = &[include_str!("../migrations/0001-schema.sql")];

pub fn create(path: &Path) -> Result<Connection> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    migrate(&mut conn)?;
    Ok(conn)
}

pub fn open(path: &Path) -> Result<Connection> {
    let mut conn = existing(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    migrate(&mut conn)?;
    Ok(conn)
}

pub fn open_read_only(path: &Path) -> Result<Connection> {
    existing(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
}

fn existing(path: &Path, flags: OpenFlags) -> Result<Connection> {
    if !path.is_file() {
        return Err(Error::failed(format!(
            "No Beka database at {}. Run `beka init` to create one.",
            path.display()
        )));
    }
    let conn = Connection::open_with_flags(path, flags)?;
    configure(&conn)?;
    Ok(conn)
}

#[cfg(test)]
pub fn open_in_memory() -> Result<Connection> {
    let mut conn = Connection::open_in_memory()?;
    configure(&conn)?;
    migrate(&mut conn)?;
    Ok(conn)
}

fn configure(conn: &Connection) -> Result<()> {
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(())
}

pub fn migrate(conn: &mut Connection) -> Result<()> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let version = usize::try_from(version).unwrap_or(usize::MAX);
    if version > MIGRATIONS.len() {
        return Err(Error::failed(
            "This database was written by a newer beka; update beka to use it.",
        ));
    }
    if version == MIGRATIONS.len() {
        return Ok(());
    }
    let tx = conn.transaction()?;
    for (index, migration) in MIGRATIONS.iter().enumerate().skip(version) {
        tx.execute_batch(migration)?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
    }
    activity::install_triggers(&tx)?;
    tx.commit()?;
    Ok(())
}

pub fn today(conn: &Connection) -> Result<String> {
    Ok(conn.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_once_to_the_latest_version() {
        let mut conn = open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, MIGRATIONS.len() as i64);
        let uncategorized: i64 = conn
            .query_row(
                "SELECT count(*) FROM categories WHERE name = 'Uncategorized' AND builtin = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(uncategorized, 1);
    }

    #[test]
    fn only_create_makes_a_new_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("typo").join("beka.db");
        let missing = format!(
            "No Beka database at {}. Run `beka init` to create one.",
            path.display()
        );
        assert_eq!(open(&path).unwrap_err(), Error::failed(missing.clone()));
        assert_eq!(open_read_only(&path).unwrap_err(), Error::failed(missing));
        assert!(!path.parent().unwrap().exists());

        create(&path).unwrap();
        assert!(open(&path).is_ok());
        assert!(open_read_only(&path).is_ok());
    }

    #[test]
    fn refuses_a_newer_database() {
        let mut conn = open_in_memory().unwrap();
        conn.pragma_update(None, "user_version", MIGRATIONS.len() as i64 + 1)
            .unwrap();
        assert!(migrate(&mut conn).is_err());
    }

    #[test]
    fn every_table_is_strict() {
        let conn = open_in_memory().unwrap();
        let loose: i64 = conn
            .query_row(
                "SELECT count(*) FROM pragma_table_list WHERE schema = 'main' AND type = 'table' AND name NOT LIKE 'sqlite_%' AND strict = 0",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(loose, 0);
    }

    #[test]
    fn checks_dates_and_paystub_lines() {
        let conn = open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO members (name) VALUES ('Sam');
             INSERT INTO jobs (member_id, employer) VALUES (1, 'Acme');",
        )
        .unwrap();
        let insert = |date: &str, lines: &str| {
            conn.execute(
                "INSERT INTO paystubs (job_id, date, gross_cents, net_cents, lines) VALUES (1, ?1, 100, 90, ?2)",
                (date, lines),
            )
        };
        let good = r#"[{"name":"Federal","amount_cents":10,"kind":"tax"}]"#;
        assert!(insert("2026-01-15", good).is_ok());
        assert!(insert("2026-02-30", good).is_err());
        assert!(insert("01/15/2026", good).is_err());
        for bad in [
            "not json",
            "{}",
            r#"[{"name":"Federal","amount_cents":1.5,"kind":"tax"}]"#,
            r#"[{"name":"Federal","amount_cents":10,"kind":"bonus"}]"#,
            r#"[{"name":" ","amount_cents":10,"kind":"tax"}]"#,
            r#"[{"name":"Federal","amount_cents":10,"kind":"tax","extra":1}]"#,
        ] {
            assert!(insert("2026-01-15", bad).is_err(), "{bad}");
        }
    }
}
