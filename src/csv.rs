pub struct Record {
    pub line: usize,
    pub values: Vec<String>,
}

pub fn parse(text: &str) -> Vec<Record> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut records = Vec::new();
    let (mut line, mut start) = (1, 1);
    let mut values = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let ends_line = c == '\n' || (c == '\r' && chars.peek() != Some(&'\n'));
        line += usize::from(ends_line);
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            (true, '"') => quoted = false,
            (true, _) => field.push(c),
            (false, '"') if field.is_empty() => quoted = true,
            (false, ',') => values.push(std::mem::take(&mut field)),
            (false, '\n' | '\r') if ends_line => {
                values.push(std::mem::take(&mut field));
                records.push(Record {
                    line: start,
                    values: std::mem::take(&mut values),
                });
                start = line;
            }
            (false, '\r') => {}
            (false, _) => field.push(c),
        }
    }
    if !field.is_empty() || !values.is_empty() {
        values.push(field);
        records.push(Record {
            line: start,
            values,
        });
    }
    records.retain(|record| record.values.iter().any(|value| !value.trim().is_empty()));
    records
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quotes_line_endings_and_blank_lines() {
        for ending in ["\n", "\r\n", "\r"] {
            let text = "\u{feff}date,merchant\n2026-11-01,\"Smith, \"\"Jo\"\"\"\n\n2026-11-02,\"two\nlines\"\n,\na,b"
                .replace('\n', ending);
            let read: Vec<(usize, Vec<String>)> = parse(&text)
                .into_iter()
                .map(|record| (record.line, record.values))
                .collect();
            let expected = [
                (1, ["date", "merchant"].map(String::from).to_vec()),
                (
                    2,
                    ["2026-11-01", "Smith, \"Jo\""].map(String::from).to_vec(),
                ),
                (
                    4,
                    vec!["2026-11-02".to_string(), format!("two{ending}lines")],
                ),
                (7, ["a", "b"].map(String::from).to_vec()),
            ];
            assert_eq!(read, expected, "{ending:?}");
        }
        assert!(parse("").is_empty());
    }
}
