use rusqlite::Connection;

use super::prose::{and_list, text};
use super::report::Report;
use super::{KEPT_KINDS, count, note};
use crate::error::Result;

pub fn categories(conn: &Connection, report: &mut Report) -> Result<()> {
    conn.execute_batch(
        "UPDATE main.categories SET id = (SELECT id FROM old.categories WHERE builtin = 1)
         WHERE builtin = 1 AND EXISTS (SELECT 1 FROM old.categories WHERE builtin = 1);
         INSERT INTO main.categories (id, name, type)
         SELECT id, name, type FROM old.categories WHERE builtin = 0 ORDER BY id;",
    )?;
    let hidden = lines(
        conn,
        "SELECT name FROM old.categories WHERE hidden = 1 ORDER BY name",
    )?;
    if !hidden.is_empty() {
        note(
            conn,
            "Hidden categories",
            &format!(
                "The web app hid {} from its category lists.",
                and_list(&hidden)
            ),
        )?;
    }
    report.moved("which categories were hidden", "notes", hidden.len());
    Ok(())
}

pub fn recurring(conn: &Connection) -> Result<()> {
    conn.execute(
        &format!(
            "INSERT INTO main.recurring (id, merchant, name, frequency, match_mode,
               reference_amount_cents, amount_mode, manual_amount_cents, anchor_date, category_id,
               account_id, card_id, status, checked_at, created_at)
             SELECT r.id, r.merchant, r.name, r.frequency, r.match_mode, r.reference_amount,
               r.amount_mode, r.manual_amount, r.anchor_date, r.category_id,
               CASE WHEN a.kind IN {KEPT_KINDS} THEN r.account_id END,
               r.card_id, r.status, r.checked_at, r.created_at
             FROM old.recurring AS r LEFT JOIN old.accounts AS a ON a.id = r.account_id
             WHERE r.status <> 'suggested'
             ORDER BY r.id"
        ),
        [],
    )?;
    Ok(())
}

pub fn imports(conn: &Connection, report: &mut Report) -> Result<()> {
    conn.execute_batch(
        "CREATE TEMP TABLE import_pieces AS
         WITH grouped AS (
           SELECT import_id AS old_id, account_id, count(*) AS rows
           FROM old.transactions WHERE import_id IS NOT NULL
           GROUP BY import_id, account_id
         ),
         numbered AS (
           SELECT grouped.*,
             row_number() OVER (PARTITION BY old_id ORDER BY account_id) AS part,
             count(*) OVER (PARTITION BY old_id) AS parts
           FROM grouped
         )
         SELECT numbered.*,
           CASE WHEN part = 1 THEN old_id
             ELSE (SELECT coalesce(max(id), 0) FROM old.imports)
               + sum(part > 1) OVER (ORDER BY old_id, part ROWS UNBOUNDED PRECEDING)
           END AS new_id
         FROM numbered;
         INSERT INTO main.imports (id, imported_at, account_id, file_name, added, skipped)
         SELECT p.new_id, i.imported_at, p.account_id, i.file_name,
           max(CASE WHEN p.parts = 1 THEN i.added ELSE p.rows END, 0),
           CASE WHEN p.part = 1 THEN max(i.skipped, 0) ELSE 0 END
         FROM temp.import_pieces AS p JOIN old.imports AS i ON i.id = p.old_id
         ORDER BY p.new_id;",
    )?;
    report.moved(
        "imports that spanned several accounts, split into one import per account",
        "imports",
        count(
            conn,
            "SELECT count(DISTINCT old_id) FROM temp.import_pieces WHERE parts > 1",
        )?,
    );
    let empty = lines(
        conn,
        "SELECT 'Import ' || id || coalesce(' of ' || nullif(file_name, ''), '') || ' on '
           || imported_at || ': ' || added || ' added, ' || skipped || ' skipped.'
         FROM old.imports
         WHERE id NOT IN (SELECT old_id FROM temp.import_pieces)
         ORDER BY id",
    )?;
    if !empty.is_empty() {
        note(
            conn,
            "Imports with no transactions",
            &text(
                &[
                    "The web app recorded these imports, but none of their transactions remain."
                        .to_string(),
                ],
                &empty.join("\n"),
            ),
        )?;
    }
    report.moved("imports with no transactions left", "notes", empty.len());
    Ok(())
}

pub fn transactions(conn: &Connection, report: &mut Report) -> Result<()> {
    conn.execute_batch(
        "INSERT INTO main.transactions (id, date, account_id, merchant, description, amount_cents,
           category_id, recurring_id, not_recurring, import_id)
         SELECT t.id, t.date, t.account_id, t.merchant, t.description, t.amount, t.category_id,
           CASE WHEN r.status <> 'suggested' THEN t.recurring_id END,
           t.not_recurring, p.new_id
         FROM old.transactions AS t
         LEFT JOIN old.recurring AS r ON r.id = t.recurring_id
         LEFT JOIN temp.import_pieces AS p ON p.old_id = t.import_id AND p.account_id = t.account_id
         ORDER BY t.id;
         DROP TABLE temp.import_pieces;",
    )?;
    let notes = lines(
        conn,
        "SELECT 'Transaction ' || id || ': ' || trim(notes)
         FROM old.transactions WHERE trim(notes) <> '' ORDER BY id",
    )?;
    if !notes.is_empty() {
        note(
            conn,
            "Transaction notes",
            &text(
                &["Notes from the web app, by transaction id.".to_string()],
                &notes.join("\n"),
            ),
        )?;
    }
    report.moved("transaction notes", "notes", notes.len());
    Ok(())
}

fn lines(conn: &Connection, sql: &str) -> Result<Vec<String>> {
    let mut statement = conn.prepare(sql)?;
    let rows = statement.query_map([], |row| row.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
