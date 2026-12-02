const MONTH_NAMES: [&str; 12] = [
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i64,
    pub month: i64,
    pub day: i64,
}

impl Date {
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        let number = |range: std::ops::Range<usize>| -> Option<i64> {
            let part = &text[range];
            part.bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| part.parse().ok())
                .flatten()
        };
        Self::new(number(0..4)?, number(5..7)?, number(8..10)?)
    }

    pub fn new(year: i64, month: i64, day: i64) -> Option<Self> {
        ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month))
            .then_some(Self { year, month, day })
    }

    fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        Self { year, month, day }
    }

    fn days(self) -> i64 {
        let year = if self.month <= 2 {
            self.year - 1
        } else {
            self.year
        };
        let era = year.div_euclid(400);
        let yoe = year - era * 400;
        let mp = (self.month + 9) % 12;
        let doy = (153 * mp + 2) / 5 + self.day - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.days() + days)
    }

    pub fn add_months(self, months: i64) -> Self {
        let index = self.year * 12 + self.month - 1 + months;
        let (year, month) = (index.div_euclid(12), index.rem_euclid(12) + 1);
        Self {
            year,
            month,
            day: self.day.min(days_in_month(year, month)),
        }
    }

    pub fn month(self) -> Month {
        Month {
            year: self.year,
            month: self.month,
        }
    }

    pub fn long(self) -> String {
        format!("{} {}, {}", self.month().word(), self.day, self.year)
    }

    pub fn short(self) -> String {
        format!("{} {}", self.month().abbreviation(), self.day)
    }
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

pub fn days_between(from: Date, to: Date) -> i64 {
    to.days() - from.days()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month {
    pub year: i64,
    pub month: i64,
}

impl Month {
    pub fn parse(text: &str) -> Option<Self> {
        Date::parse(&format!("{text}-01")).map(Date::month)
    }

    pub fn shift(self, months: i64) -> Self {
        self.first().add_months(months).month()
    }

    pub fn first(self) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }

    pub fn last(self) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: days_in_month(self.year, self.month),
        }
    }

    pub fn name(self) -> String {
        format!("{} {}", self.word(), self.year)
    }

    pub fn word(self) -> &'static str {
        let index = usize::try_from(self.month - 1).unwrap_or_default();
        MONTH_NAMES[index]
    }

    pub fn abbreviation(self) -> &'static str {
        &self.word()[..3]
    }

    pub fn through(self, last: Self) -> Vec<Self> {
        std::iter::successors(Some(self), |month| Some(month.shift(1)))
            .take_while(|month| *month <= last)
            .collect()
    }
}

impl std::fmt::Display for Month {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    #[test]
    fn reads_only_real_dates() {
        assert_eq!(date("2024-02-29").to_string(), "2024-02-29");
        for bad in ["2026-02-29", "2026-13-01", "2026-1-05", "2026-01-00", "x"] {
            assert_eq!(Date::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn counts_days_across_months_and_years() {
        let cases = [
            ("2026-01-01", "2026-01-31", 30),
            ("2025-12-31", "2026-01-01", 1),
            ("2024-02-28", "2024-03-01", 2),
            ("2026-11-06", "2025-11-06", -365),
        ];
        for (from, to, days) in cases {
            assert_eq!(days_between(date(from), date(to)), days, "{from} {to}");
            assert_eq!(date(from).add_days(days), date(to));
        }
    }

    #[test]
    fn steps_months_keeping_the_day_when_it_fits() {
        let cases = [
            ("2026-01-31", 1, "2026-02-28"),
            ("2024-01-31", 1, "2024-02-29"),
            ("2026-11-15", 3, "2027-02-15"),
            ("2026-03-31", -1, "2026-02-28"),
            ("2026-11-06", -12, "2025-11-06"),
        ];
        for (from, months, to) in cases {
            assert_eq!(date(from).add_months(months), date(to), "{from} {months}");
        }
    }

    #[test]
    fn walks_and_names_months() {
        let october = Month::parse("2025-10").unwrap();
        let months: Vec<String> = october
            .through(Month::parse("2026-01").unwrap())
            .iter()
            .map(Month::to_string)
            .collect();
        assert_eq!(months, ["2025-10", "2025-11", "2025-12", "2026-01"]);
        assert_eq!(october.name(), "October 2025");
        assert_eq!(october.abbreviation(), "Oct");
        assert_eq!(date("2026-09-06").long(), "September 6, 2026");
        assert_eq!(date("2026-09-06").short(), "Sep 6");
        assert_eq!(october.last().to_string(), "2025-10-31");
        assert_eq!(Month::parse("2025-13"), None);
    }
}
