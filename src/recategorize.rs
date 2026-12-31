use rusqlite::params_from_iter;
use rusqlite::types::Value as Sql;
use serde_json::{Value, json};

use crate::command::{Command, Context, Field, Handler, Input, Kind};
use crate::error::{Error, Result};
use crate::records::refs;
use crate::recurring::link;

fn ids(context: &Context, given: &str) -> Result<Vec<Sql>> {
    given
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|word| !word.is_empty())
        .map(|word| refs::resolve(context.conn, "transactions", word).map(Sql::Integer))
        .collect()
}

fn recategorize(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let category = refs::resolve(
        conn,
        "categories",
        input.text("category").unwrap_or_default(),
    )?;
    let mut conditions = Vec::new();
    let mut values = Vec::new();
    match (input.text("ids"), input.text("merchant")) {
        (Some(given), None) => {
            let found = ids(context, given)?;
            conditions.push(format!("id IN ({})", vec!["?"; found.len()].join(", ")));
            values.extend(found);
        }
        (None, Some(merchant)) => {
            conditions.push("merchant = ? COLLATE NOCASE".to_string());
            values.push(Sql::Text(merchant.trim().to_string()));
        }
        _ => {
            return Err(Error::usage(
                "Say which transactions with either --ids or --merchant.",
            ));
        }
    }
    if let Some(from) = input.text("only-from") {
        conditions.push("category_id = ?".to_string());
        values.push(Sql::Integer(refs::resolve(conn, "categories", from)?));
    }
    let mut statement = conn.prepare(&format!(
        "UPDATE transactions SET category_id = {category}
         WHERE {} AND category_id <> {category} RETURNING id",
        conditions.join(" AND ")
    ))?;
    let mut changed = statement
        .query_map(params_from_iter(values), |row| row.get::<_, i64>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    changed.sort_unstable();
    let linked = link::link_all(conn)?;
    let name: String = conn.query_row(
        "SELECT name FROM categories WHERE id = ?1",
        [category],
        |row| row.get(0),
    )?;
    Ok(json!({
        "category": name,
        "changed": changed.len(),
        "transactions": changed,
        "linked_to_recurring": linked,
    }))
}

pub fn command() -> Command {
    Command::new(
        "recategorize",
        "Move transactions to another category in bulk: by ids, or every transaction from a merchant.",
        Handler::Write(Box::new(recategorize)),
    )
    .keywords(&[
        "category", "categorize", "change", "move", "bulk", "fix", "uncategorized", "reassign",
    ])
    .field(
        Field::flag(
            "category",
            Kind::Reference("categories"),
            "The category to move them to, by id or name.",
        )
        .required(),
    )
    .field(Field::flag(
        "ids",
        Kind::Ids,
        "Transaction ids, separated by spaces or commas.",
    ))
    .field(Field::flag(
        "merchant",
        Kind::Text,
        "Every transaction from this merchant, compared ignoring case.",
    ))
    .field(Field::flag(
        "only-from",
        Kind::Reference("categories"),
        "Only move transactions now in this category, like Uncategorized.",
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::household::Household;

    fn household() -> Household {
        let household = Household::with_checking();
        household.run(&[
            "categories",
            "add",
            "--name",
            "Streaming",
            "--type",
            "spending",
        ]);
        household.run(&[
            "categories",
            "add",
            "--name",
            "Groceries",
            "--type",
            "spending",
        ]);
        household.import(
            &[
                "2026-04-05,Netflix,NETFLIX.COM,-15.49,Uncategorized,Checking",
                "2026-05-05,Netflix,NETFLIX.COM,-15.49,Groceries,Checking",
                "2026-05-06,Market,MARKET,-80.00,Uncategorized,Checking",
            ],
            "2026-05-10",
        );
        household
    }

    #[test]
    fn moves_a_merchants_transactions() {
        let household = household();
        let moved = household.run(&[
            "recategorize",
            "--category",
            "Streaming",
            "--merchant",
            "netflix",
            "--only-from",
            "Uncategorized",
        ]);
        assert_eq!(moved["transactions"], json!([1]));
        let moved = household.run(&[
            "recategorize",
            "--category",
            "Streaming",
            "--merchant",
            "Netflix",
        ]);
        assert_eq!(moved["transactions"], json!([2]));
    }

    #[test]
    fn moves_transactions_by_id() {
        let household = household();
        let moved = household.run(&["recategorize", "--ids", "1", "3", "--category", "Groceries"]);
        assert_eq!(
            (moved["category"].clone(), moved["transactions"].clone()),
            (json!("Groceries"), json!([1, 3]))
        );
    }

    #[test]
    fn needs_ids_or_a_merchant() {
        let household = household();
        for args in [
            &["recategorize", "--category", "Groceries"][..],
            &[
                "recategorize",
                "--category",
                "Groceries",
                "--ids",
                "1",
                "--merchant",
                "Netflix",
            ],
        ] {
            assert_eq!(
                household.fail(args),
                (
                    2,
                    "Say which transactions with either --ids or --merchant.".to_string()
                )
            );
        }
    }
}
