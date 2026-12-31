use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::dates::{add_days, add_months, days_between};
use crate::money::share;

pub const FREQUENCIES: [&str; 6] = [
    "weekly",
    "biweekly",
    "monthly",
    "quarterly",
    "semiannual",
    "yearly",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Frequency {
    Weekly,
    Biweekly,
    Monthly,
    Quarterly,
    Semiannual,
    Yearly,
}

enum Every {
    Days(i64),
    Months(i64),
}

impl Every {
    fn days(&self) -> f64 {
        match self {
            Self::Days(days) => *days as f64,
            Self::Months(months) => *months as f64 * 30.4375,
        }
    }
}

impl Frequency {
    pub const ALL: [Self; 6] = [
        Self::Weekly,
        Self::Biweekly,
        Self::Monthly,
        Self::Quarterly,
        Self::Semiannual,
        Self::Yearly,
    ];

    fn interval_and_tolerance(self) -> (Every, f64) {
        match self {
            Self::Weekly => (Every::Days(7), 2.0),
            Self::Biweekly => (Every::Days(14), 2.0),
            Self::Monthly => (Every::Months(1), 5.0),
            Self::Quarterly => (Every::Months(3), 12.0),
            Self::Semiannual => (Every::Months(6), 20.0),
            Self::Yearly => (Every::Months(12), 25.0),
        }
    }

    pub fn fits(self, gap: i64) -> bool {
        let (every, tolerance) = self.interval_and_tolerance();
        (gap as f64 - every.days()).abs() <= tolerance
    }

    pub fn at_least_half(self, gap: i64) -> bool {
        gap as f64 >= self.interval_and_tolerance().0.days() / 2.0
    }

    pub fn overdue(self, from: Date, on: Date) -> bool {
        let (every, tolerance) = self.interval_and_tolerance();
        days_between(from, on) as f64 > 2.0 * every.days() + tolerance
    }

    pub fn is_rare(self) -> bool {
        matches!(self, Self::Semiannual | Self::Yearly)
    }

    pub fn monthly(self, amount_cents: i64) -> i64 {
        match self.interval_and_tolerance().0 {
            Every::Days(days) => share(amount_cents * 52 * 7 / days, 12),
            Every::Months(months) => share(amount_cents, months),
        }
    }

    fn step(self, date: Date, times: i64) -> Date {
        match self.interval_and_tolerance().0 {
            Every::Days(days) => add_days(date, days * times),
            Every::Months(months) => add_months(date, months * times),
        }
    }

    pub fn next_charge(self, last: Option<Date>, anchor: Option<Date>, on: Date) -> Option<Date> {
        let after = |start| {
            (1..)
                .map(|times| self.step(start, times))
                .find(|day| *day >= on)
        };
        match last.or(anchor.filter(|anchor| *anchor < on)) {
            Some(start) => after(start),
            None => {
                let anchor = anchor?;
                (0..)
                    .map(|times| self.step(anchor, -times))
                    .take_while(|day| *day >= on)
                    .last()
            }
        }
    }
}

pub fn near(amount_cents: i64, reference_cents: i64) -> bool {
    4 * (amount_cents - reference_cents).abs() <= reference_cents
}

pub fn median(values: &[i64]) -> i64 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let middle = sorted.len() / 2;
    match (sorted.len() % 2, sorted.get(middle)) {
        (_, None) => 0,
        (1, Some(upper)) => *upper,
        (_, Some(upper)) => share(sorted[middle - 1] + upper, 2),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn date(text: &str) -> Date {
        text.parse().unwrap()
    }

    #[test]
    fn expects_the_next_charge_on_or_after_the_day() {
        let monthly = Frequency::Monthly;
        let cases = [
            (
                monthly,
                Some("2026-11-09"),
                None,
                "2026-11-06",
                Some("2026-12-09"),
            ),
            (
                monthly,
                Some("2026-11-09"),
                None,
                "2027-01-31",
                Some("2027-02-09"),
            ),
            (
                monthly,
                Some("2026-01-31"),
                None,
                "2026-04-15",
                Some("2026-04-30"),
            ),
            (
                monthly,
                Some("2026-11-02"),
                None,
                "2026-11-02",
                Some("2026-12-02"),
            ),
            (
                Frequency::Yearly,
                None,
                Some("2027-03-15"),
                "2026-11-06",
                Some("2027-03-15"),
            ),
            (
                Frequency::Yearly,
                None,
                Some("2031-04-01"),
                "2026-11-06",
                Some("2027-04-01"),
            ),
            (
                Frequency::Yearly,
                None,
                Some("2020-09-01"),
                "2027-01-31",
                Some("2027-09-01"),
            ),
            (monthly, None, None, "2026-11-06", None),
        ];
        for (frequency, last, anchor, on, next) in cases {
            assert_eq!(
                frequency.next_charge(last.map(date), anchor.map(date), date(on)),
                next.map(date),
                "{last:?} {anchor:?} {on}"
            );
        }
    }

    #[test]
    fn compares_amounts_and_takes_medians() {
        assert!(near(1250, 1000));
        assert!(!near(1251, 1000));
        assert_eq!(median(&[3, 1, 2]), 2);
        assert_eq!(median(&[1, 2]), 2);
        assert_eq!(median(&[]), 0);
        assert_eq!(Frequency::Yearly.monthly(13900), 1158);
    }

    #[test]
    fn offers_every_frequency_by_name() {
        assert_eq!(json!(Frequency::ALL), json!(FREQUENCIES));
    }
}
