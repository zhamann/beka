use rusqlite::ErrorCode;

use crate::records::tables;

pub fn sentence(error: &rusqlite::Error) -> String {
    match error {
        rusqlite::Error::SqliteFailure(_, Some(message)) => from_message(message),
        other => finish(&other.to_string()),
    }
}

pub fn is_foreign_key(error: &rusqlite::Error) -> bool {
    error.sqlite_error_code() == Some(ErrorCode::ConstraintViolation)
        && error.to_string().contains("FOREIGN KEY")
}

fn from_message(message: &str) -> String {
    if let Some(name) = message.strip_prefix("CHECK constraint failed: ") {
        return finish(name);
    }
    if let Some(target) = message.strip_prefix("UNIQUE constraint failed: ") {
        let (table, column) = split_target(target);
        return format!(
            "Another {} already has that {}.",
            tables::singular(table),
            column
        );
    }
    if let Some(target) = message.strip_prefix("NOT NULL constraint failed: ") {
        let (table, column) = split_target(target);
        return finish(&format!(
            "{column} is required for every {}",
            tables::singular(table)
        ));
    }
    if message == "FOREIGN KEY constraint failed" {
        return "That refers to a record that doesn't exist.".to_string();
    }
    finish(message)
}

fn split_target(target: &str) -> (&str, String) {
    let first = target.split(", ").next().unwrap_or(target);
    let (table, column) = first.split_once('.').unwrap_or(("", first));
    let column = column.strip_suffix("_cents").unwrap_or(column);
    let column = column.strip_suffix("_id").unwrap_or(column);
    (table, column.replace('_', " "))
}

pub fn finish(text: &str) -> String {
    let text = text.trim();
    let mut chars = text.chars();
    let mut sentence: String = match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => return "Something went wrong.".to_string(),
    };
    if !sentence.ends_with(['.', '?', '!']) {
        sentence.push('.');
    }
    sentence
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn failure(sql: &str) -> String {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch("INSERT INTO members (name) VALUES ('Sam');")
            .unwrap();
        sentence(&conn.execute_batch(sql).unwrap_err())
    }

    #[test]
    fn reads_failures_as_sentences() {
        let cases = [
            (
                "INSERT INTO members (name) VALUES ('sam')",
                "Another member already has that name.",
            ),
            (
                "INSERT INTO accounts (name, kind) VALUES ('Cash', 'wallet')",
                "An account's kind is checking, savings, credit_card or loan.",
            ),
            (
                "INSERT INTO accounts (name) VALUES ('Cash')",
                "Kind is required for every account.",
            ),
            (
                "INSERT INTO jobs (member_id, employer) VALUES (99, 'Acme')",
                "That refers to a record that doesn't exist.",
            ),
            (
                "DELETE FROM categories WHERE builtin = 1",
                "Uncategorized is built in, so it can't be deleted.",
            ),
        ];
        for (sql, expected) in cases {
            assert_eq!(failure(sql), expected, "{sql}");
        }
    }

    #[test]
    fn finishes_text_as_a_sentence() {
        assert_eq!(finish("no such table: x"), "No such table: x.");
        assert_eq!(finish("Done."), "Done.");
    }
}
