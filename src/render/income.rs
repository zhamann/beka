use jiff::civil::Date;
use serde_json::Value;

use super::columns::{Column, Key, Segment, columns};
use super::page::{
    Page, cents, date, document, escape, incoming, items, month, monthly_lede, plural, sheet, text,
};
use crate::dates::Month;
use crate::money::format_money;

const KINDS: [(&str, &str); 3] = [
    ("pre_tax", "Before tax"),
    ("tax", "Taxes"),
    ("post_tax", "After tax"),
];

struct Earned<'a> {
    month: Month,
    total: i64,
    shown: &'a Value,
}

fn stub(job: &Value) -> String {
    let lines = items(&job["lines"]);
    let withheld: String = KINDS
        .iter()
        .flat_map(|(kind, heading)| {
            let mine: Vec<&Value> = lines.iter().filter(|line| line["kind"] == *kind).collect();
            let head = (!mine.is_empty())
                .then(|| format!("<li class=\"group\">{heading}</li>"))
                .into_iter();
            head.chain(mine.into_iter().map(|line| {
                format!(
                    "<li><span class=\"indent\">{}</span><span class=\"num\">{}</span></li>",
                    escape(text(&line["name"])),
                    format_money(-cents(&line["amount"]))
                )
            }))
        })
        .collect();
    let employer: Vec<String> = lines
        .iter()
        .filter(|line| line["kind"] == "employer")
        .map(|line| {
            format!(
                "{} {}",
                escape(text(&line["name"])),
                format_money(cents(&line["amount"]))
            )
        })
        .collect();
    let employer = if employer.is_empty() {
        String::new()
    } else {
        format!(
            "<p class=\"muted\">The employer also paid {}.</p>",
            employer.join(", ")
        )
    };
    let count = usize::try_from(job["paystubs"].as_u64().unwrap_or(0)).unwrap_or(0);
    format!(
        r#"<article class="card">
<h3>{employer_name}</h3>
<p class="muted">{member}, {count}</p>
<ul class="statement">
<li><span>Gross pay</span><span class="num">{gross}</span></li>
{withheld}
<li class="subtotal"><span>Net pay</span><span class="num">{net}</span></li>
</ul>
{employer}
</article>"#,
        employer_name = escape(text(&job["job"])),
        member = escape(text(&job["member"])),
        count = plural(count, "paystub", "paystubs"),
        gross = format_money(cents(&job["gross"])),
        net = incoming(cents(&job["net"])),
    )
}

fn sources(earned: &Earned) -> String {
    let sources = items(&earned.shown["sources"]);
    if sources.is_empty() {
        return String::new();
    }
    let rows: String = sources
        .iter()
        .map(|source| {
            let count = usize::try_from(source["transactions"].as_u64().unwrap_or(0)).unwrap_or(0);
            format!(
                "<li><span>{}<span class=\"muted\">, {}</span></span><span class=\"num\">{}</span></li>",
                escape(text(&source["merchant"])),
                plural(count, "deposit", "deposits"),
                incoming(cents(&source["amount"]))
            )
        })
        .collect();
    format!(
        r#"<article class="card">
<h3>What came in</h3>
<p class="muted">Transactions in an income category.</p>
<ul class="statement">{rows}
<li class="subtotal"><span>Total</span><span class="num">{}</span></li>
</ul>
</article>"#,
        incoming(earned.total)
    )
}

fn detail(earned: &Earned, on: Option<Date>) -> String {
    let paystubs = items(&earned.shown["paystubs"]);
    let stubs = if paystubs.is_empty() {
        String::new()
    } else {
        format!(
            "<header><h3>Paystubs</h3><p>What the paychecks were before taxes and deductions. Their net pay arrives as the deposits above, so it isn't added again.</p></header>\n<div class=\"cards\">{}</div>",
            paystubs.iter().map(stub).collect::<String>()
        )
    };
    let so_far = if on.map(Month::of) == Some(earned.month) {
        " so far"
    } else {
        ""
    };
    sheet(
        &earned.month.name(),
        "",
        &format!(
            "<p class=\"headline\"><span class=\"figure big\">{}</span><span class=\"muted\">came in{so_far}</span></p>\n<div class=\"cards\">{}</div>\n{stubs}",
            incoming(earned.total),
            sources(earned)
        ),
    )
}

fn overview(earned: &[Earned], on: Option<Date>) -> String {
    let current = on.map(Month::of);
    let chart = columns(
        &earned
            .iter()
            .map(|month| Column {
                month: month.month,
                partial: Some(month.month) == current,
                bars: vec![vec![Segment {
                    cents: month.total,
                    tone: "income",
                }]],
            })
            .collect::<Vec<_>>(),
        &[Key {
            label: "Income",
            tone: "income",
        }],
        "Income by month",
    );
    let row = |class: &str, head: String, total: i64| {
        format!(
            "<tr{class}><th scope=\"row\">{head}</th><td class=\"num\">{}</td></tr>",
            incoming(total)
        )
    };
    let rows: String = earned
        .iter()
        .rev()
        .map(|month| {
            let so_far = if Some(month.month) == current {
                " <span class=\"muted\">so far</span>"
            } else {
                ""
            };
            row("", format!("{}{so_far}", month.month.name()), month.total)
        })
        .collect();
    let total = row(
        " class=\"total\"",
        "Total".to_string(),
        earned.iter().map(|month| month.total).sum(),
    );
    sheet(
        "Month by month",
        "Every transaction in an income category, paychecks included.",
        &format!(
            r#"{chart}
<div class="table-wrap"><table>
<thead><tr><th scope="col">Month</th><th scope="col" class="num">Income</th></tr></thead>
<tbody>{rows}</tbody>
<tfoot>{total}</tfoot>
</table></div>"#
        ),
    )
}

pub fn page(view: &Value) -> String {
    let on = date(&view["on"]);
    let earned: Vec<Earned> = items(&view["months"])
        .iter()
        .filter_map(|shown| {
            Some(Earned {
                month: month(&shown["month"])?,
                total: cents(&shown["total"]),
                shown,
            })
        })
        .collect();
    let months: Vec<Month> = earned.iter().map(|month| month.month).collect();
    let mut sections = vec![overview(&earned, on)];
    sections.extend(
        earned
            .iter()
            .rev()
            .filter(|month| {
                !items(&month.shown["paystubs"]).is_empty()
                    || !items(&month.shown["sources"]).is_empty()
            })
            .map(|month| detail(month, on)),
    );
    document(&Page {
        title: "Income",
        lede: monthly_lede(&months, on),
        sections,
    })
}
