use crate::command::Context;
use crate::error::Result;

pub fn sync_annual_fee(context: &Context, account_id: i64) -> Result<()> {
    let Context { conn, today } = context;
    let (name, fee, month): (String, Option<i64>, Option<i64>) = conn.query_row(
        "SELECT name, CASE WHEN kind = 'credit_card' THEN annual_fee_cents END, annual_fee_month
         FROM accounts WHERE id = ?1",
        [account_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let Some(fee) = fee.filter(|fee| *fee > 0) else {
        conn.execute("DELETE FROM recurring WHERE card_id = ?1", [account_id])?;
        return Ok(());
    };
    let anchor = month.map(|month| format!("{}-{month:02}-01", today.year()));
    conn.execute(
        "INSERT INTO recurring (merchant, name, frequency, match_mode, reference_amount_cents,
           amount_mode, manual_amount_cents, anchor_date, account_id, card_id, status, created_at)
         VALUES (?1, ?1, 'yearly', 'near', ?2, 'latest', ?2, ?3, ?4, ?4, 'active',
           strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
         ON CONFLICT (card_id) DO UPDATE SET
           name = excluded.name,
           reference_amount_cents = excluded.reference_amount_cents,
           manual_amount_cents = excluded.manual_amount_cents,
           anchor_date = excluded.anchor_date
         WHERE name IS NOT excluded.name
           OR reference_amount_cents IS NOT excluded.reference_amount_cents
           OR manual_amount_cents IS NOT excluded.manual_amount_cents
           OR anchor_date IS NOT excluded.anchor_date",
        (format!("{name} annual fee"), fee, anchor, account_id),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use jiff::civil::date;
    use rusqlite::Connection;

    fn fee_row(conn: &Connection) -> Option<(String, i64, Option<String>)> {
        conn.query_row(
            "SELECT name, manual_amount_cents, anchor_date FROM recurring WHERE card_id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .ok()
    }

    fn sync(conn: &Connection) -> Result<()> {
        let today = date(2026, 12, 2);
        sync_annual_fee(&Context { conn, today }, 1)
    }

    #[test]
    fn keeps_a_cards_fee_in_step_as_a_recurring_payment() {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO accounts (name, kind, annual_fee_cents, annual_fee_month)
             VALUES ('Travel Card', 'credit_card', 9500, 3);",
        )
        .unwrap();
        sync(&conn).unwrap();
        assert_eq!(
            fee_row(&conn),
            Some((
                "Travel Card annual fee".to_string(),
                9500,
                Some("2026-03-01".to_string())
            ))
        );

        conn.execute_batch(
            "UPDATE accounts SET annual_fee_cents = 12500, annual_fee_month = NULL WHERE id = 1;",
        )
        .unwrap();
        sync(&conn).unwrap();
        assert_eq!(
            fee_row(&conn),
            Some(("Travel Card annual fee".to_string(), 12500, None))
        );

        let changes_before = crate::activity::last_id(&conn).unwrap();
        sync(&conn).unwrap();
        assert_eq!(crate::activity::last_id(&conn).unwrap(), changes_before);

        conn.execute_batch("UPDATE accounts SET annual_fee_cents = 0 WHERE id = 1;")
            .unwrap();
        sync(&conn).unwrap();
        assert_eq!(fee_row(&conn), None);
    }

    #[test]
    fn deleting_a_card_removes_its_fee() {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO accounts (name, kind, annual_fee_cents) VALUES ('Card', 'credit_card', 9500);",
        )
        .unwrap();
        sync(&conn).unwrap();
        conn.execute_batch("DELETE FROM accounts WHERE id = 1;")
            .unwrap();
        assert_eq!(fee_row(&conn), None);
    }
}
