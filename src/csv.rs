pub fn parse(text: &str) -> Vec<Vec<String>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            (true, '"') => quoted = false,
            (true, _) => field.push(c),
            (false, '"') if field.is_empty() => quoted = true,
            (false, ',') => row.push(std::mem::take(&mut field)),
            (false, '\n' | '\r') => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            (false, _) => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows.retain(|row| row.iter().any(|value| !value.trim().is_empty()));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quotes_line_endings_and_blank_lines() {
        let rows = parse(
            "\u{feff}date,merchant\r\n2026-11-01,\"Smith, \"\"Jo\"\"\"\r\n\r\n2026-11-02,\"two\nlines\"\n,\n",
        );
        assert_eq!(
            rows,
            [
                vec!["date", "merchant"],
                vec!["2026-11-01", "Smith, \"Jo\""],
                vec!["2026-11-02", "two\nlines"],
            ]
        );
        assert!(parse("").is_empty());
        assert_eq!(parse("a,b"), [vec!["a", "b"]]);
    }
}
