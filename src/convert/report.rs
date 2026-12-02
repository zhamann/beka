use rusqlite::Connection;
use serde_json::{Map, Value, json};

use crate::error::Result;

const TABLES: [&str; 9] = [
    "members",
    "accounts",
    "categories",
    "imports",
    "recurring",
    "transactions",
    "jobs",
    "paystubs",
    "notes",
];

const DROPPED: [(&str, &str); 7] = [
    (
        "reward categories no card bonus uses",
        "SELECT count(*) FROM old.reward_categories AS r
         WHERE NOT EXISTS (SELECT 1 FROM old.card_bonuses AS b WHERE b.reward_category_id = r.id)",
    ),
    (
        "category colors",
        "SELECT count(*) FROM old.categories WHERE color IS NOT NULL",
    ),
    ("freshness settings", "SELECT count(*) FROM old.settings"),
    ("agent keys", "SELECT count(*) FROM old.agent_keys"),
    ("activity log entries", "SELECT count(*) FROM old.activity"),
    (
        "stored recurring suggestions",
        "SELECT count(*) FROM old.recurring WHERE status = 'suggested'",
    ),
    (
        "who made each import (app or agent)",
        "SELECT count(*) FROM old.imports",
    ),
];

#[derive(Default)]
pub struct Report {
    moved: Vec<Value>,
    dropped: Vec<Value>,
}

impl Report {
    pub fn moved(&mut self, what: &str, into: &str, records: usize) {
        if records > 0 {
            self.moved
                .push(json!({ "what": what, "into": into, "records": records }));
        }
    }

    pub fn dropped(&mut self, conn: &Connection) -> Result<()> {
        for (what, sql) in DROPPED {
            let records: i64 = conn.query_row(sql, [], |row| row.get(0))?;
            if records > 0 {
                self.dropped
                    .push(json!({ "what": what, "records": records }));
            }
        }
        Ok(())
    }

    pub fn finish(self, counts: Value) -> Value {
        json!({ "counts": counts, "moved": self.moved, "dropped": self.dropped })
    }
}

pub fn counts(conn: &Connection) -> Result<Value> {
    let mut counts = Map::new();
    for table in TABLES {
        let count: i64 =
            conn.query_row(&format!("SELECT count(*) FROM main.{table}"), [], |row| {
                row.get(0)
            })?;
        counts.insert(table.to_string(), Value::from(count));
    }
    Ok(Value::Object(counts))
}
