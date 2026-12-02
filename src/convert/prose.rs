use serde_json::Value;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub fn dollars(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let magnitude = cents.unsigned_abs();
    let whole = (magnitude / 100).to_string();
    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{sign}${grouped}.{:02}", magnitude % 100)
}

pub fn json_dollars(value: &Value) -> Option<String> {
    value.as_f64().map(|cents| dollars(cents.round() as i64))
}

pub fn number(value: f64) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".to_string()
    } else {
        text.to_string()
    }
}

pub fn percent(fraction: f64) -> String {
    format!("{}%", number(fraction * 100.0))
}

pub fn month(number: i64) -> Option<&'static str> {
    let index = usize::try_from(number).ok()?.checked_sub(1)?;
    MONTHS.get(index).copied()
}

pub fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

pub fn words(code: &str) -> String {
    code.replace('_', " ")
}

pub fn schedule(value: &Value) -> Option<String> {
    let whole = |key: &str| value.get(key).and_then(Value::as_i64);
    match value.get("kind")?.as_str()? {
        kind @ ("weekly" | "biweekly") => Some(format!(
            "{kind}, with a payday on {}",
            value.get("anchor")?.as_str()?
        )),
        "semimonthly" => match value.get("days")?.as_array()?.as_slice() {
            [first, second] => Some(format!(
                "twice a month, on days {} and {}",
                first.as_i64()?,
                second.as_i64()?
            )),
            _ => None,
        },
        "monthly" => Some(format!("monthly, on day {}", whole("day")?)),
        "quarterly" => {
            let first = whole("month")?;
            let months = (0..4)
                .map(|quarter| month(first + 3 * quarter).map(str::to_string))
                .collect::<Option<Vec<_>>>()?;
            Some(format!(
                "quarterly, on day {} of {}",
                whole("day")?,
                and_list(&months)
            ))
        }
        "yearly" => Some(format!(
            "yearly, on {} {}",
            month(whole("month")?)?,
            whole("day")?
        )),
        _ => None,
    }
}

pub fn business_day(rule: &str) -> String {
    match rule {
        "previous" => {
            "Paydays on a weekend or holiday move to the business day before.".to_string()
        }
        "next" => "Paydays on a weekend or holiday move to the business day after.".to_string(),
        "none" => "Paydays don't move for weekends or holidays.".to_string(),
        other => format!("Weekend and holiday rule: {other}."),
    }
}

pub fn described(label: &str, raw: &str, describe: impl Fn(&Value) -> Option<String>) -> String {
    serde_json::from_str::<Value>(raw)
        .ok()
        .and_then(|value| describe(&value))
        .unwrap_or_else(|| as_stored(label, raw))
}

pub fn as_stored(label: &str, raw: &str) -> String {
    format!("{label} as stored: {raw}")
}

pub fn text(lines: &[String], paragraph: &str) -> String {
    let paragraph = paragraph.trim();
    match (lines.is_empty(), paragraph.is_empty()) {
        (_, true) => lines.join("\n"),
        (true, false) => paragraph.to_string(),
        (false, false) => format!("{}\n\n{paragraph}", lines.join("\n")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn writes_money_and_rates_for_people() {
        let cases = [
            (0, "$0.00"),
            (5, "$0.05"),
            (95000, "$950.00"),
            (624018, "$6,240.18"),
            (28741290, "$287,412.90"),
            (-123456789, "-$1,234,567.89"),
        ];
        for (cents, text) in cases {
            assert_eq!(dollars(cents), text, "{cents}");
        }
        assert_eq!(percent(0.06125), "6.125%");
        assert_eq!(percent(0.054900000000000004), "5.49%");
        assert_eq!(number(15000.0), "15000");
        assert_eq!(number(1.25), "1.25");
    }

    #[test]
    fn describes_pay_schedules() {
        let cases = [
            (
                json!({"kind": "semimonthly", "days": [15, 31]}),
                Some("twice a month, on days 15 and 31"),
            ),
            (
                json!({"kind": "biweekly", "anchor": "2026-10-30"}),
                Some("biweekly, with a payday on 2026-10-30"),
            ),
            (
                json!({"kind": "monthly", "day": 1}),
                Some("monthly, on day 1"),
            ),
            (
                json!({"kind": "quarterly", "month": 2, "day": 10}),
                Some("quarterly, on day 10 of February, May, August and November"),
            ),
            (
                json!({"kind": "yearly", "month": 3, "day": 15}),
                Some("yearly, on March 15"),
            ),
            (json!({"kind": "fortnightly"}), None),
            (json!({"kind": "yearly", "month": 13, "day": 1}), None),
        ];
        for (value, expected) in cases {
            assert_eq!(schedule(&value).as_deref(), expected, "{value}");
        }
    }

    #[test]
    fn keeps_what_it_cant_describe_as_stored() {
        assert_eq!(
            described("Pay", r#"{"type":"stipend"}"#, |_| None),
            r#"Pay as stored: {"type":"stipend"}"#
        );
        assert_eq!(
            described("Pay", "not json", |_| Some("never".to_string())),
            "Pay as stored: not json"
        );
    }
}
