use serde::{Serialize, Serializer};
use serde_json::{Number, Value};

pub fn parse_dollars(input: &str) -> Result<i64, String> {
    let invalid = || format!("\"{input}\" isn't a dollar amount like 12.34.");
    let text: String = input.trim().chars().filter(|c| *c != ',').collect();
    let (negative, text) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.as_str()),
    };
    let text = text.strip_prefix('$').unwrap_or(text);
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let digits = |part: &str| part.chars().all(|c| c.is_ascii_digit());
    if whole.is_empty() && fraction.is_empty()
        || fraction.len() > 2
        || !digits(whole)
        || !digits(fraction)
    {
        return Err(invalid());
    }
    let whole: i64 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok().ok_or_else(invalid)?
    };
    let fraction: i64 = format!("{fraction:0<2}").parse().ok().ok_or_else(invalid)?;
    let cents = whole
        .checked_mul(100)
        .and_then(|cents| cents.checked_add(fraction))
        .ok_or_else(invalid)?;
    Ok(if negative { -cents } else { cents })
}

pub fn share(total: i64, count: i64) -> i64 {
    if count <= 0 {
        return 0;
    }
    (2 * total + count).div_euclid(2 * count)
}

pub fn format_money(cents: i64) -> String {
    let magnitude = cents.unsigned_abs();
    format!(
        "{}${}.{:02}",
        minus(cents),
        grouped(magnitude / 100),
        magnitude % 100
    )
}

pub fn format_whole_dollars(cents: i64) -> String {
    let rounded = (cents.unsigned_abs() + 50) / 100;
    format!("{}${}", minus(cents), grouped(rounded))
}

fn minus(cents: i64) -> &'static str {
    if cents < 0 { "\u{2212}" } else { "" }
}

fn grouped(whole: u64) -> String {
    let digits = whole.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

pub fn as_dollars<S: Serializer>(cents: &i64, serializer: S) -> Result<S::Ok, S::Error> {
    dollars(*cents).serialize(serializer)
}

pub fn dollars(cents: i64) -> Value {
    let sign = if cents < 0 { "-" } else { "" };
    let magnitude = cents.unsigned_abs();
    let text = format!("{sign}{}.{:02}", magnitude / 100, magnitude % 100);
    serde_json::from_str::<Number>(&text)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dollars_into_cents() {
        let cases = [
            ("12.34", 1234),
            ("12", 1200),
            ("12.5", 1250),
            (".5", 50),
            ("-3.07", -307),
            ("$1,234.56", 123456),
            ("-$0.01", -1),
            ("0", 0),
        ];
        for (input, cents) in cases {
            assert_eq!(parse_dollars(input), Ok(cents), "{input}");
        }
    }

    #[test]
    fn rejects_what_isnt_dollars() {
        for input in ["", "-", "12.345", "abc", "1.2.3", "12e3", ".", "--5"] {
            assert!(parse_dollars(input).is_err(), "{input}");
        }
    }

    #[test]
    fn shares_round_halves_up() {
        let cases = [
            ((5, 2), 3),
            ((-5, 2), -2),
            ((7, 3), 2),
            ((1158 * 12, 12), 1158),
            ((1, 0), 0),
        ];
        for ((total, count), share_of) in cases {
            assert_eq!(share(total, count), share_of, "{total}/{count}");
        }
    }

    #[test]
    fn formats_money_for_people_with_a_true_minus_sign() {
        let cases = [
            (0, "$0.00", "$0"),
            (5, "$0.05", "$0"),
            (99_950, "$999.50", "$1,000"),
            (123_456_789, "$1,234,567.89", "$1,234,568"),
            (-1_545, "\u{2212}$15.45", "\u{2212}$15"),
            (-100_000_000, "\u{2212}$1,000,000.00", "\u{2212}$1,000,000"),
        ];
        for (cents, money, whole) in cases {
            assert_eq!(format_money(cents), money, "{cents}");
            assert_eq!(format_whole_dollars(cents), whole, "{cents}");
        }
    }

    #[test]
    fn writes_dollars_with_two_decimals() {
        let cases = [
            (1234, "12.34"),
            (1200, "12.00"),
            (-307, "-3.07"),
            (-1, "-0.01"),
            (0, "0.00"),
        ];
        for (cents, text) in cases {
            assert_eq!(dollars(cents).to_string(), text, "{cents}");
        }
    }
}
