use rusqlite::Row;
use rusqlite::types::ValueRef;
use serde_json::{Map, Number, Value};

use crate::{lines, money};

const BOOLEANS: [&str; 3] = ["archived", "builtin", "not_recurring"];

fn raw_row(row: &Row) -> rusqlite::Result<Map<String, Value>> {
    let statement = row.as_ref();
    let mut map = Map::new();
    for index in 0..statement.column_count() {
        let name = statement.column_name(index)?.to_string();
        map.insert(name, raw_value(row.get_ref(index)?));
    }
    Ok(map)
}

pub fn row(row: &Row) -> rusqlite::Result<Value> {
    raw_row(row).map(record)
}

pub fn raw_value(value: ValueRef) -> Value {
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(number) => Value::from(number),
        ValueRef::Real(number) => Number::from_f64(number)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        ValueRef::Text(bytes) => Value::String(String::from_utf8_lossy(bytes).into_owned()),
        ValueRef::Blob(bytes) => Value::String(bytes.iter().map(|b| format!("{b:02x}")).collect()),
    }
}

pub fn record(map: Map<String, Value>) -> Value {
    let shown = map
        .into_iter()
        .map(|(key, value)| match key.strip_suffix("_cents") {
            Some(name) => (name.to_string(), cents(&value)),
            None if key == "lines" => (key, lines::present(&value)),
            None if BOOLEANS.contains(&key.as_str()) => {
                let flag = value.as_i64().map(|n| Value::Bool(n != 0)).unwrap_or(value);
                (key, flag)
            }
            None => (key, value),
        })
        .collect();
    Value::Object(shown)
}

fn cents(value: &Value) -> Value {
    value.as_i64().map(money::dollars).unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shows_cents_as_dollars_and_flags_as_booleans() {
        let Value::Object(map) = json!({
            "id": 1,
            "amount_cents": -1250,
            "annual_fee_cents": null,
            "archived": 1,
            "lines": "[{\"amount_cents\":500,\"kind\":\"tax\",\"name\":\"Federal\"}]",
        }) else {
            unreachable!()
        };
        let shown = record(map);
        assert_eq!(shown["amount"].to_string(), "-12.50");
        assert_eq!(shown["annual_fee"], Value::Null);
        assert_eq!(shown["archived"], true);
        assert_eq!(shown["lines"][0]["amount"].to_string(), "5.00");
        assert!(shown.get("amount_cents").is_none());
    }
}
