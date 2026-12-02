use serde_json::{Map, Value, json};

use crate::money;

pub const KINDS: [&str; 4] = ["tax", "pre_tax", "post_tax", "employer"];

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
    let kind = match line.get("kind") {
        Some(Value::String(kind)) if KINDS.contains(&kind.as_str()) => kind,
        _ => {
            return Err(format!(
                "The line \"{name}\" needs a kind of tax, pre_tax, post_tax or employer."
            ));
        }
    };
    Ok(json!({ "name": name, "amount_cents": amount_cents, "kind": kind }))
}

pub fn present(stored: &Value) -> Value {
    let Some(items) = stored
        .as_str()
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .and_then(|value| value.as_array().cloned())
    else {
        return stored.clone();
    };
    Value::Array(
        items
            .into_iter()
            .map(|item| {
                json!({
                    "name": item["name"],
                    "amount": item["amount_cents"].as_i64().map(money::dollars).unwrap_or(Value::Null),
                    "kind": item["kind"],
                })
            })
            .collect(),
    )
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

    #[test]
    fn shows_stored_lines_in_dollars() {
        let stored =
            Value::String(parse(r#"[{"name": "Tax", "amount": 12, "kind": "tax"}]"#).unwrap());
        let shown = present(&stored);
        assert_eq!(shown[0]["amount"].to_string(), "12.00");
        assert_eq!(shown[0]["name"], "Tax");
    }
}
