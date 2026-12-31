use rusqlite::Connection;

use super::{Table, tables};

pub fn describe(conn: &Connection, table: &Table, id: i64) -> rusqlite::Result<String> {
    let mut statement = conn.prepare(
        "SELECT t.name, k.\"from\" FROM sqlite_schema AS t, pragma_foreign_key_list(t.name) AS k
         WHERE t.type = 'table' AND k.\"table\" = ?1 AND k.on_delete IN ('RESTRICT', 'NO ACTION')
         ORDER BY t.name",
    )?;
    let links: Vec<(String, String)> = statement
        .query_map([table.name], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut uses = Vec::new();
    for (source, column) in links {
        let count: i64 = conn.query_row(
            &format!("SELECT count(*) FROM \"{source}\" WHERE \"{column}\" = ?1"),
            [id],
            |row| row.get(0),
        )?;
        if count > 0 {
            let noun = if count == 1 {
                tables::singular(&source)
            } else {
                &source
            };
            uses.push(format!("{count} {noun}"));
        }
    }
    let singular = table.singular;
    Ok(if uses.is_empty() {
        format!("Other records still use {singular} {id}.")
    } else {
        format!(
            "{} {id} is still used by {}; move or remove those first.",
            capitalized(singular),
            joined(&uses)
        )
    })
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn joined(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn names_what_still_uses_a_record() {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO members (name) VALUES ('Sam');
             INSERT INTO accounts (name, kind, owner_id) VALUES ('Checking', 'checking', 1);
             INSERT INTO jobs (member_id, employer, deposit_account_id) VALUES (1, 'Acme', 1);
             INSERT INTO transactions (date, account_id, merchant, amount_cents, category_id)
               VALUES ('2026-01-02', 1, 'Cafe', -500, 1), ('2026-01-03', 1, 'Cafe', -500, 1);",
        )
        .unwrap();
        assert_eq!(
            describe(&conn, &tables::ACCOUNTS, 1).unwrap(),
            "Account 1 is still used by 1 job and 2 transactions; move or remove those first."
        );
        assert_eq!(
            describe(&conn, &tables::MEMBERS, 1).unwrap(),
            "Member 1 is still used by 1 account and 1 job; move or remove those first."
        );
    }
}
