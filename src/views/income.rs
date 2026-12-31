use jiff::civil::Date;
use rusqlite::Connection;
use serde::Serialize;

use crate::command::{Context, Input};
use crate::dates::Month;
use crate::db;
use crate::error::Result;
use crate::lines::Line;
use crate::money::as_dollars;
use crate::on::Months;

#[derive(Serialize)]
pub struct Source {
    pub merchant: String,
    category: String,
    pub transactions: usize,
    #[serde(serialize_with = "as_dollars")]
    pub amount: i64,
}

#[derive(Serialize)]
pub struct Paystubs {
    pub job: String,
    pub member: String,
    pub paystubs: usize,
    #[serde(serialize_with = "as_dollars")]
    pub gross: i64,
    #[serde(serialize_with = "as_dollars")]
    pub net: i64,
    pub lines: Vec<Line>,
}

#[derive(Serialize)]
pub struct MonthIncome {
    pub month: Month,
    #[serde(serialize_with = "as_dollars")]
    pub total: i64,
    pub sources: Vec<Source>,
    pub paystubs: Vec<Paystubs>,
}

#[derive(Serialize)]
pub struct Income {
    pub on: Date,
    pub months: Vec<MonthIncome>,
}

fn paystubs(conn: &Connection, month: Month) -> Result<Vec<Paystubs>> {
    let (from, to) = (month.first, month.last());
    let mut found = db::rows(
        conn,
        "SELECT j.id, j.employer, m.name, count(*), sum(p.gross_cents), sum(p.net_cents)
         FROM paystubs p JOIN jobs j ON j.id = p.job_id JOIN members m ON m.id = j.member_id
         WHERE p.date BETWEEN ?1 AND ?2
         GROUP BY j.id ORDER BY j.employer COLLATE NOCASE, j.id",
        (from, to),
        |row| {
            let paystubs = Paystubs {
                job: row.get(1)?,
                member: row.get(2)?,
                paystubs: row.get(3)?,
                gross: row.get(4)?,
                net: row.get(5)?,
                lines: Vec::new(),
            };
            Ok((row.get::<_, i64>(0)?, paystubs))
        },
    )?;
    for (job_id, paystubs) in &mut found {
        paystubs.lines = db::rows(
            conn,
            "SELECT json_extract(l.value, '$.name'), json_extract(l.value, '$.kind') AS kind,
               sum(json_extract(l.value, '$.amount_cents'))
             FROM paystubs p, json_each(p.lines) l
             WHERE p.job_id = ?1 AND p.date BETWEEN ?2 AND ?3
             GROUP BY 1, 2 ORDER BY min(p.date), min(l.key)",
            (*job_id, from, to),
            |row| {
                Ok(Line {
                    name: row.get(0)?,
                    kind: db::named(row, "kind")?,
                    amount: row.get(2)?,
                })
            },
        )?;
    }
    Ok(found.into_iter().map(|(_, paystubs)| paystubs).collect())
}

fn sources(conn: &Connection, month: Month) -> Result<Vec<Source>> {
    Ok(db::rows(
        conn,
        "SELECT min(t.merchant), c.name, count(*), sum(t.amount_cents)
         FROM transactions t JOIN categories c ON c.id = t.category_id
         WHERE c.type = 'income' AND t.date BETWEEN ?1 AND ?2
         GROUP BY lower(t.merchant), c.id ORDER BY sum(t.amount_cents) DESC",
        (month.first, month.last()),
        |row| {
            Ok(Source {
                merchant: row.get(0)?,
                category: row.get(1)?,
                transactions: row.get(2)?,
                amount: row.get(3)?,
            })
        },
    )?)
}

pub fn income(context: &Context, input: &Input) -> Result<Income> {
    let months = Months::read(context, input)?;
    let by_month = months
        .shown()
        .map(|month| {
            let sources = sources(context.conn, month)?;
            Ok(MonthIncome {
                month,
                total: sources.iter().map(|source| source.amount).sum(),
                sources,
                paystubs: paystubs(context.conn, month)?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(Income {
        on: months.on,
        months: by_month,
    })
}
