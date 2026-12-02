use rusqlite::Connection;

use super::prose::{and_list, dollars, text};
use super::report::Report;
use super::terms::{self, Columns, Terms};
use super::{KEPT_KINDS, count, note};
use crate::constraint::finish;
use crate::error::{Error, Result};

struct Account {
    id: i64,
    name: String,
    kind: String,
    subtype: String,
    institution: String,
    last4: String,
    owner_id: Option<i64>,
    owner: Option<String>,
    notes: String,
    archived_at: Option<String>,
}

#[derive(Default)]
struct Tally {
    identity: usize,
    balances: usize,
    notes: usize,
    archived: usize,
    loans: usize,
    cards: usize,
    cut: usize,
    recurring: usize,
}

pub fn refuse_cut_accounts_in_use(conn: &Connection) -> Result<()> {
    let mut statement = conn.prepare(&format!(
        "SELECT a.name, a.kind, count(*) FROM old.accounts AS a
         JOIN old.transactions AS t ON t.account_id = a.id
         WHERE a.kind NOT IN {KEPT_KINDS}
         GROUP BY a.id ORDER BY a.id"
    ))?;
    let in_use = statement
        .query_map([], |row| {
            let name: String = row.get(0)?;
            let kind: String = row.get(1)?;
            let transactions: i64 = row.get(2)?;
            let plural = if transactions == 1 { "" } else { "s" };
            Ok(format!(
                "{name} ({}) has {transactions} transaction{plural}",
                kind_label(&kind)
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if in_use.is_empty() {
        return Ok(());
    }
    Err(Error::failed(format!(
        "Beka tracks only checking, savings, credit card and loan accounts, but {}. In the web app, change {} kind to checking or savings, or move the transactions to another account, then convert again.",
        and_list(&in_use),
        if in_use.len() == 1 {
            "its"
        } else {
            "each one's"
        }
    )))
}

pub fn members(conn: &Connection, report: &mut Report) -> Result<()> {
    conn.execute(
        "INSERT INTO main.members (id, name, details)
         SELECT id, name, CASE WHEN birth_year IS NULL THEN '' ELSE 'Born in ' || birth_year || '.' END
         FROM old.members ORDER BY id",
        [],
    )?;
    report.moved(
        "member birth years",
        "member details",
        count(
            conn,
            "SELECT count(*) FROM old.members WHERE birth_year IS NOT NULL",
        )?,
    );
    Ok(())
}

pub fn accounts(conn: &Connection, report: &mut Report) -> Result<()> {
    let mut tally = Tally::default();
    for account in old_accounts(conn)? {
        if is_kept(&account.kind) {
            keep(conn, &account, &mut tally)?;
        } else {
            keep_as_note(conn, &account, &mut tally)?;
        }
    }
    let into = "account details, or the notes for accounts Beka doesn't track";
    report.moved(
        "account subtypes, institutions and last four digits",
        into,
        tally.identity,
    );
    report.moved("account balances", into, tally.balances);
    report.moved("account notes", into, tally.notes);
    report.moved("archive dates", into, tally.archived);
    report.moved(
        "loan types, due days, original amounts and escrow",
        "account details",
        tally.loans,
    );
    report.moved(
        "card rewards, bonuses, credits and terms",
        "account details",
        tally.cards,
    );
    report.moved(
        "brokerage, retirement, HSA and asset accounts",
        "notes",
        tally.cut,
    );
    report.moved(
        "recurring payments charged to those accounts",
        "notes",
        tally.recurring,
    );
    Ok(())
}

fn old_accounts(conn: &Connection) -> Result<Vec<Account>> {
    let mut statement = conn.prepare(
        "SELECT a.id, a.name, a.kind, a.subtype, a.institution, a.last4, a.owner_id, m.name,
           a.notes, a.archived_at
         FROM old.accounts AS a LEFT JOIN old.members AS m ON m.id = a.owner_id
         ORDER BY a.id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(Account {
            id: row.get(0)?,
            name: row.get(1)?,
            kind: row.get(2)?,
            subtype: row.get(3)?,
            institution: row.get(4)?,
            last4: row.get(5)?,
            owner_id: row.get(6)?,
            owner: row.get(7)?,
            notes: row.get(8)?,
            archived_at: row.get(9)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn is_kept(kind: &str) -> bool {
    matches!(kind, "checking" | "savings" | "credit_card" | "loan")
}

fn kind_label(kind: &str) -> &str {
    match kind {
        "brokerage" => "a brokerage account",
        "retirement" => "a retirement account",
        "hsa" => "an HSA",
        "asset" => "an asset",
        other => other,
    }
}

fn keep(conn: &Connection, account: &Account, tally: &mut Tally) -> Result<()> {
    let terms = match account.kind.as_str() {
        "loan" => terms::loan(conn, account.id)?,
        "credit_card" => terms::card(conn, account.id)?,
        _ => None,
    };
    match (&terms, account.kind.as_str()) {
        (Some(_), "loan") => tally.loans += 1,
        (Some(_), _) => tally.cards += 1,
        _ => {}
    }
    let (terms_lines, columns) = match terms {
        Some(Terms { lines, columns }) => (lines, columns),
        None => (Vec::new(), Columns::default()),
    };
    let mut lines = identity(account, tally);
    if !account.subtype.trim().is_empty() {
        lines.insert(0, finish(&format!("Subtype: {}", account.subtype.trim())));
    }
    lines.extend(balances(conn, account, tally)?);
    lines.extend(terms_lines);
    lines.extend(archived(account, tally));
    conn.execute(
        "INSERT INTO main.accounts (id, name, kind, owner_id, interest_rate, minimum_payment_cents,
           annual_fee_cents, annual_fee_month, archived, details)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        rusqlite::params![
            account.id,
            account.name,
            account.kind,
            account.owner_id,
            columns.interest_rate,
            columns.minimum_payment,
            columns.annual_fee,
            columns.annual_fee_month,
            account.archived_at.is_some(),
            text(&lines, &notes(account, tally)),
        ],
    )?;
    Ok(())
}

fn keep_as_note(conn: &Connection, account: &Account, tally: &mut Tally) -> Result<()> {
    tally.cut += 1;
    let kind = match account.kind.as_str() {
        "brokerage" => "Brokerage account",
        "retirement" => "Retirement account",
        "hsa" => "HSA",
        "asset" => "Asset",
        other => other,
    };
    let subtype = account.subtype.trim();
    let mut lines = vec![if subtype.is_empty() {
        format!("{kind}.")
    } else {
        finish(&format!("{kind}: {subtype}"))
    }];
    lines.extend(identity(account, tally));
    lines.push(match &account.owner {
        Some(owner) => finish(&format!("Owner: {owner}")),
        None => "Owned jointly.".to_string(),
    });
    lines.extend(balances(conn, account, tally)?);
    lines.extend(archived(account, tally));
    let recurring = recurring_charged_to(conn, account.id)?;
    tally.recurring += recurring.len();
    lines.extend(recurring);
    lines.push(
        "Beka doesn't track this kind of account, so the web app's account was kept as this note."
            .to_string(),
    );
    note(conn, &account.name, &text(&lines, &notes(account, tally)))
}

fn identity(account: &Account, tally: &mut Tally) -> Vec<String> {
    let mut lines = Vec::new();
    if !account.institution.trim().is_empty() {
        lines.push(finish(&format!(
            "Institution: {}",
            account.institution.trim()
        )));
    }
    if !account.last4.is_empty() {
        lines.push(format!("Account number ends in {}.", account.last4));
    }
    if !lines.is_empty() || !account.subtype.trim().is_empty() {
        tally.identity += 1;
    }
    lines
}

fn balances(conn: &Connection, account: &Account, tally: &mut Tally) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT amount, as_of FROM old.balances WHERE account_id = ?1
         ORDER BY as_of DESC, id DESC",
    )?;
    let rows = statement
        .query_map([account.id], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    tally.balances += rows.len();
    let Some(((amount, as_of), earlier)) = rows.split_first() else {
        return Ok(Vec::new());
    };
    let owed = matches!(account.kind.as_str(), "loan" | "credit_card");
    let label = if owed { "Balance owed" } else { "Balance" };
    let mut lines = vec![format!("{label} {} as of {as_of}.", dollars(*amount))];
    if !earlier.is_empty() {
        let earlier: Vec<String> = earlier
            .iter()
            .map(|(amount, as_of)| format!("{} on {as_of}", dollars(*amount)))
            .collect();
        lines.push(format!("Earlier balances: {}.", earlier.join(", ")));
    }
    Ok(lines)
}

fn archived(account: &Account, tally: &mut Tally) -> Option<String> {
    let at = account.archived_at.as_deref()?;
    tally.archived += 1;
    Some(format!("Archived on {}.", at.get(..10).unwrap_or(at)))
}

fn notes(account: &Account, tally: &mut Tally) -> String {
    let notes = account.notes.trim();
    if !notes.is_empty() {
        tally.notes += 1;
    }
    notes.to_string()
}

fn recurring_charged_to(conn: &Connection, account_id: i64) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT name, status FROM old.recurring
         WHERE account_id = ?1 AND status <> 'suggested' ORDER BY id",
    )?;
    let rows = statement.query_map([account_id], |row| {
        let name: String = row.get(0)?;
        let status: String = row.get(1)?;
        Ok(format!(
            "Recurring payment {} ({status}) is charged to this account.",
            name.trim()
        ))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
