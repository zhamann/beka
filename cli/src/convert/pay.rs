use serde_json::Value;

use super::prose::{as_stored, described, json_dollars, number, schedule, words};

const DEDUCTION_TYPES: [(&str, &str); 16] = [
    ("traditional_401k", "Traditional 401(k)"),
    ("traditional_403b", "Traditional 403(b)"),
    ("traditional_457b", "457(b)"),
    ("roth_401k", "Roth 401(k) or 403(b)"),
    ("hsa", "HSA"),
    ("health_fsa", "Health FSA"),
    ("dependent_care_fsa", "Dependent care FSA"),
    ("medical", "Medical insurance"),
    ("dental", "Dental insurance"),
    ("vision", "Vision insurance"),
    ("commuter", "Commuter benefits"),
    ("life_insurance", "Life insurance"),
    ("disability_insurance", "Disability insurance"),
    ("espp", "Employee stock purchase"),
    ("union_dues", "Union dues"),
    ("other", "Other"),
];

const CONTRIBUTION_TYPES: [(&str, &str); 3] = [
    ("retirement_match", "Retirement match"),
    ("hsa", "HSA contribution"),
    ("other", "Other"),
];

pub fn pay(raw: &str) -> String {
    described("Pay", raw, |value| match text(value, "type")? {
        "salary" => Some(format!(
            "Pay: salary of {} a year.",
            json_dollars(value.get("annual")?)?
        )),
        "hourly" => {
            let overtime = value.get("overtimeHours")?.as_f64()?;
            let overtime = if overtime > 0.0 {
                format!(", plus {} overtime hours", number(overtime))
            } else {
                String::new()
            };
            Some(format!(
                "Pay: {} an hour, {} hours each pay period{overtime}.",
                json_dollars(value.get("rate")?)?,
                number(value.get("hoursPerPeriod")?.as_f64()?)
            ))
        }
        _ => None,
    })
}

pub fn paid(raw: &str) -> String {
    described("Schedule", raw, |value| {
        schedule(value).map(|when| format!("Paid {when}."))
    })
}

pub fn w4(raw: &str) -> String {
    described("Form W-4", raw, |value| {
        let status = match text(value, "filingStatus")? {
            "married_jointly" => "married filing jointly".to_string(),
            other => words(other),
        };
        let multiple = if value.get("multipleJobs")?.as_bool()? {
            "multiple jobs checked"
        } else {
            "multiple jobs not checked"
        };
        let money = |key: &str| json_dollars(value.get(key)?);
        Some(format!(
            "Form W-4: {status}, {multiple}, dependents {}, other income {}, deductions {}, extra withholding {} a paycheck.",
            money("dependentsAmount")?,
            money("otherIncome")?,
            money("deductions")?,
            money("extraWithholding")?
        ))
    })
}

pub fn tax(label: &str, raw: &str) -> String {
    described(label, raw, |value| {
        let on_bonus = match value.get("bonusPercent") {
            None | Some(Value::Null) => String::new(),
            Some(percent) => format!(", and {}% of bonuses", number(percent.as_f64()?)),
        };
        Some(format!("{label}: {}{on_bonus}.", rule(value)?))
    })
}

pub fn deductions(raw: &str) -> Vec<String> {
    each("Deductions", "Deduction", raw, |value| {
        let treatment = match text(value, "treatment")? {
            "pretax_income" => "taken before income tax",
            "pretax_all" => "taken before income and payroll taxes",
            "posttax" => "taken after taxes",
            _ => return None,
        };
        let kind = text(value, "type")?;
        let coverage = match (kind, text(value, "hsaCoverage")) {
            ("hsa", Some("family")) => ", family coverage",
            ("hsa", Some("self")) => ", self-only coverage",
            _ => "",
        };
        let bonus = if value.get("appliesToBonus")?.as_bool()? {
            ", also from bonuses"
        } else {
            ""
        };
        Some(format!(
            "Deduction: {}, {}, {treatment}{coverage}{bonus}.",
            named(value, &DEDUCTION_TYPES)?,
            rule(value)?
        ))
    })
}

pub fn contributions(raw: &str) -> Vec<String> {
    each(
        "Employer contributions",
        "Employer contribution",
        raw,
        |value| {
            Some(format!(
                "Employer contribution: {}, {}.",
                named(value, &CONTRIBUTION_TYPES)?,
                rule(value)?
            ))
        },
    )
}

pub fn bonus(raw: &str) -> String {
    described("Bonus", raw, |value| {
        let amount = match text(value, "mode")? {
            "percent" => format!("{}% of yearly pay", number(value.get("value")?.as_f64()?)),
            "amount" => json_dollars(value.get("value")?)?,
            _ => return None,
        };
        let paid = if value.get("withPaycheck")?.as_bool()? {
            "with a regular paycheck"
        } else {
            "separately"
        };
        Some(format!(
            "Bonus: {amount}, {}, paid {paid}.",
            schedule(value.get("schedule")?)?
        ))
    })
}

fn rule(value: &Value) -> Option<String> {
    match text(value, "mode")? {
        "percent" => Some(format!("{}% of pay", number(value.get("value")?.as_f64()?))),
        "amount" => Some(format!("{} a paycheck", json_dollars(value.get("value")?)?)),
        _ => None,
    }
}

fn named(value: &Value, types: &[(&str, &str)]) -> Option<String> {
    let name = text(value, "name")?.trim();
    let kind = text(value, "type")?;
    let label = types
        .iter()
        .find(|(code, _)| *code == kind)
        .map_or_else(|| words(kind), |(_, label)| (*label).to_string());
    if label.eq_ignore_ascii_case(name) {
        Some(name.to_string())
    } else {
        Some(format!("{name} ({label})"))
    }
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key)?.as_str()
}

fn each(
    label: &str,
    one: &str,
    raw: &str,
    describe: impl Fn(&Value) -> Option<String>,
) -> Vec<String> {
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Array(items)) => items
            .iter()
            .map(|item| describe(item).unwrap_or_else(|| as_stored(one, &item.to_string())))
            .collect(),
        _ => vec![as_stored(label, raw)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_the_sample_jobs_settings() {
        assert_eq!(
            pay(r#"{"type":"hourly","rate":3150,"hoursPerPeriod":72,"overtimeHours":4}"#),
            "Pay: $31.50 an hour, 72 hours each pay period, plus 4 overtime hours."
        );
        assert_eq!(
            w4(
                r#"{"filingStatus":"married_jointly","multipleJobs":true,"dependentsAmount":220000,"otherIncome":0,"deductions":0,"extraWithholding":0}"#
            ),
            "Form W-4: married filing jointly, multiple jobs checked, dependents $2,200.00, other income $0.00, deductions $0.00, extra withholding $0.00 a paycheck."
        );
        assert_eq!(
            tax(
                "Local tax",
                r#"{"mode":"amount","value":1200,"bonusPercent":1.5}"#
            ),
            "Local tax: $12.00 a paycheck, and 1.5% of bonuses."
        );
        assert_eq!(
            deductions(
                r#"[{"mode":"amount","value":12000,"name":"HSA","type":"hsa","treatment":"pretax_all","appliesToBonus":false,"hsaCoverage":"family"},{"mode":"percent","value":5,"name":"Roth 403(b)","type":"roth_401k","treatment":"posttax","appliesToBonus":true,"hsaCoverage":"self"},{"name":"Gym"}]"#
            ),
            [
                "Deduction: HSA, $120.00 a paycheck, taken before income and payroll taxes, family coverage.",
                "Deduction: Roth 403(b) (Roth 401(k) or 403(b)), 5% of pay, taken after taxes, also from bonuses.",
                r#"Deduction as stored: {"name":"Gym"}"#,
            ]
        );
        assert_eq!(
            contributions(
                r#"[{"mode":"percent","value":4,"name":"401(k) match","type":"retirement_match"}]"#
            ),
            ["Employer contribution: 401(k) match (Retirement match), 4% of pay."]
        );
        assert_eq!(
            bonus(
                r#"{"mode":"percent","value":5,"schedule":{"kind":"yearly","month":3,"day":15},"withPaycheck":false}"#
            ),
            "Bonus: 5% of yearly pay, yearly, on March 15, paid separately."
        );
        assert_eq!(deductions("oops"), ["Deductions as stored: oops"]);
    }
}
