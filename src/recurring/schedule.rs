use jiff::civil::Date;

use crate::dates::{add_days, add_months, days_between};

pub const FREQUENCIES: [&str; 6] = [
    "weekly",
    "biweekly",
    "monthly",
    "quarterly",
    "semiannual",
    "yearly",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frequency {
    Weekly,
    Biweekly,
    Monthly,
    Quarterly,
    Semiannual,
    Yearly,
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

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|frequency| frequency.name() == name)
    }

    pub fn name(self) -> &'static str {
        FREQUENCIES[self as usize]
    }

    fn interval(self) -> (f64, f64) {
        match self {
            Self::Weekly => (7.0, 2.0),
            Self::Biweekly => (14.0, 2.0),
            Self::Monthly => (30.4, 5.0),
            Self::Quarterly => (91.3, 12.0),
            Self::Semiannual => (182.6, 20.0),
            Self::Yearly => (365.25, 25.0),
        }
    }

    pub fn fits(self, gap: i64) -> bool {
        let (days, tolerance) = self.interval();
        (gap as f64 - days).abs() <= tolerance
    }

    pub fn at_least_half(self, gap: i64) -> bool {
        gap as f64 >= self.interval().0 / 2.0
    }

    pub fn overdue(self, from: Date, on: Date) -> bool {
        let (days, tolerance) = self.interval();
        days_between(from, on) as f64 > 2.0 * days + tolerance
    }

    pub fn is_rare(self) -> bool {
        matches!(self, Self::Semiannual | Self::Yearly)
    }

    pub fn monthly(self, amount_cents: i64) -> i64 {
        let times = match self {
            Self::Weekly => 52,
            Self::Biweekly => 26,
            Self::Monthly => 12,
            Self::Quarterly => 4,
            Self::Semiannual => 2,
            Self::Yearly => 1,
        };
        crate::money::share(amount_cents * times, 12)
    }

    pub fn step(self, date: Date, times: i64) -> Date {
        match self {
            Self::Weekly => add_days(date, 7 * times),
            Self::Biweekly => add_days(date, 14 * times),
            Self::Monthly => add_months(date, times),
            Self::Quarterly => add_months(date, 3 * times),
            Self::Semiannual => add_months(date, 6 * times),
            Self::Yearly => add_months(date, 12 * times),
        }
    }

    pub fn next_charge(self, last: Option<Date>, anchor: Option<Date>, on: Date) -> Option<Date> {
        let (start, lowest) = match (last, anchor) {
            (Some(last), _) => (last, 1),
            (None, Some(anchor)) => (anchor, i64::MIN),
            (None, None) => return None,
        };
        let mut times = lowest.max(0);
        while self.step(start, times) < on {
            times += 1;
        }
        while times > lowest && self.step(start, times - 1) >= on {
            times -= 1;
        }
        Some(self.step(start, times))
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
        (_, Some(upper)) => crate::money::share(sorted[middle - 1] + upper, 2),
    }
}

#[cfg(test)]
mod tests {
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
        assert_eq!(Frequency::parse("biweekly"), Some(Frequency::Biweekly));
    }
}
