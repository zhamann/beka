use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::money::{self, as_dollars};

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    Tax,
    PreTax,
    PostTax,
    Employer,
}

#[derive(Deserialize, Serialize)]
pub struct Line {
    pub name: String,
    #[serde(rename(deserialize = "amount_cents"), serialize_with = "as_dollars")]
    pub amount: i64,
    pub kind: LineKind,
}

const SHAPE: &str = "Paystub lines are a JSON array of {\"name\": \"Federal income tax\", \"amount\": 312.50, \"kind\": \"tax\"}, where kind is tax, pre_tax, post_tax or employer.";

pub fn parse(input: &str) -> Result<String, String> {
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(input) else {
        return Err(SHAPE.to_string());
    };
    let stored = items
        .iter()
        .map(|item| match item {
            Value::Object(line) => stored_line(line),
            _ => Err(SHAPE.to_string()),
        })
        .collect::<Result<Vec<Value>, String>>()?;
    Ok(Value::Array(stored).to_string())
}

fn stored_line(line: &Map<String, Value>) -> Result<Value, String> {
    if line.len() != 3 {
        return Err(SHAPE.to_string());
    }
    let name = match line.get("name") {
        Some(Value::String(name)) if !name.trim().is_empty() => name.trim(),
        _ => return Err(format!("Every paystub line needs a name. {SHAPE}")),
    };
    let amount_cents = match line.get("amount") {
        Some(Value::Number(amount)) => money::parse_dollars(&amount.to_string())?,
        Some(Value::String(amount)) => money::parse_dollars(amount)?,
        _ => return Err(format!("The line \"{name}\" needs an amount in dollars.")),
    };
    let kind = line
        .get("kind")
        .and_then(|kind| LineKind::deserialize(kind).ok())
        .ok_or_else(|| {
            format!("The line \"{name}\" needs a kind of tax, pre_tax, post_tax or employer.")
        })?;
    Ok(json!({ "name": name, "amount_cents": amount_cents, "kind": kind }))
}

pub fn present(stored: &Value) -> Value {
    stored
        .as_str()
        .and_then(|text| serde_json::from_str::<Vec<Line>>(text).ok())
        .map_or_else(|| stored.clone(), |lines| json!(lines))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_dollars_as_cents() {
        let stored = parse(
            r#"[{"name": "Federal income tax", "amount": 312.5, "kind": "tax"},
                {"name": "401(k)", "amount": "200", "kind": "pre_tax"}]"#,
        )
        .unwrap();
        let value: Value = serde_json::from_str(&stored).unwrap();
        assert_eq!(value[0]["amount_cents"], 31250);
        assert_eq!(value[1]["amount_cents"], 20000);
        assert_eq!(value[1]["kind"], "pre_tax");
    }

    #[test]
    fn rejects_lines_that_dont_fit() {
        for input in [
            "{}",
            "nope",
            "[1]",
            r#"[{"name": "", "amount": 1, "kind": "tax"}]"#,
            r#"[{"name": "Tax", "amount": 1.234, "kind": "tax"}]"#,
            r#"[{"name": "Tax", "amount": 1, "kind": "bonus"}]"#,
            r#"[{"name": "Tax", "amount": 1, "kind": "tax", "memo": "x"}]"#,
        ] {
            assert!(parse(input).is_err(), "{input}");
        }
    }
}
