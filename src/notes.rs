use rusqlite::{Connection, params_from_iter};
use serde_json::Value;

use crate::command::{Command, Field, Handler, Kind};
use crate::error::{Error, Result};
use crate::{db, present};

const LIMIT: i64 = 20;

pub fn search_command() -> Command {
    Command::new(
        "notes search",
        "Find notes whose topic or text mentions the words given, best matches first.",
        Handler::Read(Box::new(|context, input| {
            search(context.conn, input.text("text").unwrap_or_default())
        })),
    )
    .keywords("find search look remember fact note notes")
    .fields([Field::positional(
        "text",
        Kind::Words,
        "Words to look for, in any order.",
    )])
}

pub fn search(conn: &Connection, text: &str) -> Result<Value> {
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return Err(Error::usage("Give some words to search the notes for."));
    }
    let hits = (1..=words.len())
        .map(|word| format!("(instr(lower(topic || ' ' || text), ?{word}) > 0)"))
        .collect::<Vec<_>>()
        .join(" + ");
    let sql = format!(
        "SELECT * FROM notes WHERE {hits} > 0
         ORDER BY {hits} DESC, updated DESC, id DESC LIMIT {LIMIT}"
    );
    let found = db::rows(conn, &sql, params_from_iter(words), present::row)?;
    Ok(Value::Array(found))
}

pub fn all(conn: &Connection) -> Result<Value> {
    let sql = "SELECT * FROM notes ORDER BY updated DESC, id DESC";
    Ok(Value::Array(db::rows(conn, sql, [], present::row)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_notes_by_how_many_words_they_mention() {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO notes (topic, text) VALUES
               ('Home insurance', 'Renews every March with the same agent.'),
               ('Retirement', 'Both of us max out the Roth IRA.'),
               ('Car insurance', 'Policy renews in March.');",
        )
        .unwrap();
        let found = search(&conn, "car INSURANCE").unwrap();
        let topics: Vec<&str> = found
            .as_array()
            .unwrap()
            .iter()
            .map(|note| note["topic"].as_str().unwrap())
            .collect();
        assert_eq!(topics, ["Car insurance", "Home insurance"]);
        assert_eq!(search(&conn, "boat").unwrap(), Value::Array(Vec::new()));
    }
}
