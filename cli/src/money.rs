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
        whole.parse().map_err(|_| invalid())?
    };
    let fraction: i64 = format!("{fraction:0<2}").parse().map_err(|_| invalid())?;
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
