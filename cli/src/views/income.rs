use rusqlite::Connection;
use serde_json::{Value, json};

use crate::command::Input;
use crate::error::Result;
use crate::money::dollars;
use crate::on;

struct Range {
    from: String,
    to: String,
}

fn paystubs(conn: &Connection, range: &Range, month: &str) -> Result<(i64, Vec<Value>)> {
    let mut jobs = conn.prepare(
        "SELECT j.id, j.employer, m.name, count(*), sum(p.gross_cents), sum(p.net_cents)
         FROM paystubs p JOIN jobs j ON j.id = p.job_id JOIN members m ON m.id = j.member_id
         WHERE p.date BETWEEN ?1 AND ?2 AND substr(p.date, 1, 7) = ?3
         GROUP BY j.id ORDER BY j.employer COLLATE NOCASE, j.id",
    )?;
    let mut lines = conn.prepare(
        "SELECT json_extract(l.value, '$.name'), json_extract(l.value, '$.kind'),
           sum(json_extract(l.value, '$.amount_cents'))
         FROM paystubs p, json_each(p.lines) l
         WHERE p.job_id = ?1 AND p.date BETWEEN ?2 AND ?3 AND substr(p.date, 1, 7) = ?4
         GROUP BY 1, 2 ORDER BY min(p.date), min(l.key)",
    )?;
    let found = jobs
        .query_map((&range.from, &range.to, month), |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, i64>(5)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let net_total = found.iter().map(|job| job.5).sum();
    let shown = found
        .into_iter()
        .map(|(id, employer, member, count, gross, net)| {
            let totaled = lines
                .query_map((id, &range.from, &range.to, month), |row| {
                    Ok(json!({
                        "name": row.get::<_, String>(0)?,
                        "kind": row.get::<_, String>(1)?,
                        "amount": dollars(row.get(2)?),
                    }))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(json!({
                "job": employer,
                "member": member,
                "paystubs": count,
                "gross": dollars(gross),
                "net": dollars(net),
                "lines": totaled,
            }))
        })
        .collect::<Result<_>>()?;
    Ok((net_total, shown))
}

fn deposits(conn: &Connection, range: &Range, month: &str) -> Result<(i64, Vec<Value>)> {
    let mut statement = conn.prepare(
        "SELECT min(t.merchant), c.name, count(*), sum(t.amount_cents)
         FROM transactions t JOIN categories c ON c.id = t.category_id
         WHERE c.type = 'income' AND t.date BETWEEN ?1 AND ?2 AND substr(t.date, 1, 7) = ?3
         GROUP BY lower(t.merchant), c.id ORDER BY sum(t.amount_cents) DESC",
    )?;
    let rows = statement
        .query_map((&range.from, &range.to, month), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let total = rows.iter().map(|row| row.3).sum();
    let shown = rows
        .into_iter()
        .map(|(merchant, category, count, amount)| {
            json!({
                "merchant": merchant,
                "category": category,
                "transactions": count,
                "amount": dollars(amount),
            })
        })
        .collect();
    Ok((total, shown))
}

pub fn income(conn: &Connection, input: &Input) -> Result<Value> {
    let on = on::day(conn, input)?;
    let months = on::months(input, on)?;
    let (Some(first), Some(last)) = (months.shown.first(), months.shown.last()) else {
        return Ok(json!({ "on": on.to_string(), "months": [] }));
    };
    let range = Range {
        from: first.first().to_string(),
        to: last.last().to_string(),
    };
    let by_month = months
        .shown
        .iter()
        .map(|month| {
            let month = month.to_string();
            let (net, paid) = paystubs(conn, &range, &month)?;
            let (deposited, sources) = deposits(conn, &range, &month)?;
            Ok(json!({
                "month": month,
                "total": dollars(net + deposited),
                "paystubs": paid,
                "transactions": { "total": dollars(deposited), "sources": sources },
            }))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({ "on": on.to_string(), "months": by_month }))
}
