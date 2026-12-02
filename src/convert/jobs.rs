use rusqlite::Connection;

use super::pay;
use super::prose::{as_stored, business_day, dollars, number, schedule, text};
use super::report::Report;
use super::{KEPT_KINDS, note};
use crate::constraint::finish;
use crate::error::Result;

struct Job {
    id: i64,
    member_id: i64,
    employer: String,
    pay: String,
    schedule: String,
    business_day_rule: String,
    w4: String,
    state_tax: Option<String>,
    local_tax: Option<String>,
    deductions: String,
    contributions: String,
    bonus: Option<String>,
    deposit_id: Option<i64>,
    deposit_name: Option<String>,
    deposit_kept: bool,
}

pub fn jobs(conn: &Connection, report: &mut Report) -> Result<()> {
    let jobs = old_jobs(conn)?;
    for job in &jobs {
        let mut lines = vec![
            pay::pay(&job.pay),
            pay::paid(&job.schedule),
            business_day(&job.business_day_rule),
            pay::w4(&job.w4),
        ];
        lines.extend(
            job.state_tax
                .as_deref()
                .map(|raw| pay::tax("State tax", raw)),
        );
        lines.extend(
            job.local_tax
                .as_deref()
                .map(|raw| pay::tax("Local tax", raw)),
        );
        lines.extend(pay::deductions(&job.deductions));
        lines.extend(pay::contributions(&job.contributions));
        lines.extend(job.bonus.as_deref().map(pay::bonus));
        if let (false, Some(name)) = (job.deposit_kept, &job.deposit_name) {
            lines.push(finish(&format!("Deposited to {name}")));
        }
        lines.extend(splits(conn, job.id)?);
        conn.execute(
            "INSERT INTO main.jobs (id, member_id, employer, deposit_account_id, details)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                job.id,
                job.member_id,
                job.employer,
                job.deposit_id.filter(|_| job.deposit_kept),
                text(&lines, ""),
            ],
        )?;
    }
    report.moved(
        "job pay, schedules, W-4s, taxes, deductions, contributions, bonuses and splits",
        "job details",
        jobs.len(),
    );
    Ok(())
}

fn old_jobs(conn: &Connection) -> Result<Vec<Job>> {
    let mut statement = conn.prepare(&format!(
        "SELECT j.id, j.member_id, j.employer, j.pay, j.schedule, j.business_day_rule, j.w4,
           j.state_tax, j.local_tax, j.deductions, j.employer_contributions, j.bonus,
           j.deposit_account_id, a.name, coalesce(a.kind IN {KEPT_KINDS}, 0)
         FROM old.jobs AS j LEFT JOIN old.accounts AS a ON a.id = j.deposit_account_id
         ORDER BY j.id"
    ))?;
    let rows = statement.query_map([], |row| {
        Ok(Job {
            id: row.get(0)?,
            member_id: row.get(1)?,
            employer: row.get(2)?,
            pay: row.get(3)?,
            schedule: row.get(4)?,
            business_day_rule: row.get(5)?,
            w4: row.get(6)?,
            state_tax: row.get(7)?,
            local_tax: row.get(8)?,
            deductions: row.get(9)?,
            contributions: row.get(10)?,
            bonus: row.get(11)?,
            deposit_id: row.get(12)?,
            deposit_name: row.get(13)?,
            deposit_kept: row.get(14)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn splits(conn: &Connection, job_id: i64) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT s.mode, s.value, a.name FROM old.job_splits AS s
         JOIN old.accounts AS a ON a.id = s.account_id
         WHERE s.job_id = ?1 ORDER BY s.position, s.id",
    )?;
    let mut lines = statement
        .query_map([job_id], |row| {
            let mode: String = row.get(0)?;
            let value: f64 = row.get(1)?;
            let account: String = row.get(2)?;
            let share = match mode.as_str() {
                "amount" => dollars(value.round() as i64),
                _ => format!("{}%", number(value)),
            };
            Ok(finish(&format!(
                "Split: {share} of each paycheck goes to {account}"
            )))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if lines.len() > 1 {
        lines.push("Splits apply in the order listed, and the rest is deposited.".to_string());
    }
    Ok(lines)
}

pub fn other_income(conn: &Connection, report: &mut Report) -> Result<()> {
    let mut statement = conn.prepare(
        "SELECT o.name, m.name, o.amount, o.schedule, o.business_day_rule, o.taxable, a.name
         FROM old.other_income AS o
         JOIN old.members AS m ON m.id = o.member_id
         LEFT JOIN old.accounts AS a ON a.id = o.account_id
         ORDER BY o.id",
    )?;
    let incomes = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, bool>(5)?,
                row.get::<_, Option<String>>(6)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (name, member, amount, raw_schedule, rule, taxable, account) in &incomes {
        let receives = format!("{member} receives {}", dollars(*amount));
        let mut lines = match serde_json::from_str(raw_schedule)
            .ok()
            .as_ref()
            .and_then(schedule)
        {
            Some(when) => vec![format!("{receives} {when}.")],
            None => vec![
                format!("{receives} each time."),
                as_stored("Schedule", raw_schedule),
            ],
        };
        lines.push(business_day(rule));
        lines.push(if *taxable { "Taxable." } else { "Not taxable." }.to_string());
        lines.extend(
            account
                .as_deref()
                .map(|account| finish(&format!("Deposited to {account}"))),
        );
        note(
            conn,
            &format!("Other income: {}", name.trim()),
            &text(&lines, ""),
        )?;
    }
    report.moved("other income", "notes", incomes.len());
    Ok(())
}
