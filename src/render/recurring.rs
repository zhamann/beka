use jiff::civil::Date;
use serde_json::Value;

use super::page::{Page, cents, date, document, escape, items, long, plural, sheet, text};
use crate::money::format_money;

const OVERDUE: &str = "<span class=\"badge\">Overdue</span>";

fn when(value: &Value, on: Date) -> String {
    match date(value) {
        Some(day) if day.year() == on.year() => day.strftime("%b %-d").to_string(),
        Some(day) => day.strftime("%b %-d, %Y").to_string(),
        None => "\u{2014}".to_string(),
    }
}

fn details(payment: &Value) -> String {
    let frequency = text(&payment["frequency"]);
    let mut parts = vec![format!(
        "{}{}",
        frequency.get(..1).unwrap_or_default().to_uppercase(),
        frequency.get(1..).unwrap_or_default()
    )];
    if payment["card"].is_string() {
        parts.push("Card fee".to_string());
    } else if let Some(category) = payment["category"].as_str() {
        parts.push(category.to_string());
    }
    parts.extend(payment["account"].as_str().map(ToString::to_string));
    escape(&parts.join(", "))
}

fn row(payment: &Value, on: Date) -> String {
    let overdue = payment["overdue"].as_bool().unwrap_or(false);
    let next = when(&payment["next_charge"], on);
    let next = if overdue {
        format!("{next} {OVERDUE}")
    } else {
        next
    };
    format!(
        r#"<tr{class}><th scope="row" class="stack"><span class="name">{name}</span><span class="muted">{details}</span><span class="muted narrow-only">Next {next}</span></th><td class="wide-only">{last}</td><td class="wide-only">{next}</td><td class="num wide-only">{amount}</td><td class="num">{monthly}</td></tr>"#,
        class = if overdue { " class=\"overdue\"" } else { "" },
        name = escape(text(&payment["name"])),
        details = details(payment),
        last = when(&payment["last_charge"], on),
        amount = format_money(cents(&payment["amount"])),
        monthly = format_money(cents(&payment["monthly"])),
    )
}

fn overdue(payments: &[&Value], on: Date) -> String {
    let rows: String = payments
        .iter()
        .map(|payment| {
            format!(
                "<li><span class=\"stack\"><span class=\"name\">{}</span><span class=\"muted\">Last charged {}</span></span>{OVERDUE}</li>",
                escape(text(&payment["name"])),
                when(&payment["last_charge"], on)
            )
        })
        .collect();
    sheet(
        "Did these end?",
        "Their expected charges haven't shown up.",
        &format!("<ul class=\"statement\">{rows}</ul>"),
    )
}

pub fn page(payments: &Value, on: Date) -> String {
    let payments = items(payments);
    let monthly: i64 = payments
        .iter()
        .map(|payment| cents(&payment["monthly"]))
        .sum();
    let late: Vec<&Value> = payments
        .iter()
        .filter(|payment| payment["overdue"] == true)
        .collect();
    let mut sections = vec![sheet(
        "Every month",
        "Yearly and other payments are spread over the months, so this is what recurring payments cost in a typical month.",
        &format!(
            "<p class=\"headline\"><span class=\"figure big\">{}</span><span class=\"muted\">a month, across {}</span></p>",
            format_money(monthly),
            plural(payments.len(), "active payment", "active payments")
        ),
    )];
    if !late.is_empty() {
        sections.push(overdue(&late, on));
    }
    let rows: String = payments.iter().map(|payment| row(payment, on)).collect();
    sections.push(sheet(
        "Payments",
        "Each one's last charge and when the next is expected.",
        &format!(
            r#"<div class="table-wrap"><table class="payments">
<thead><tr><th scope="col">Payment</th><th scope="col" class="wide-only">Last charge</th><th scope="col" class="wide-only">Next charge</th><th scope="col" class="num wide-only">Amount</th><th scope="col" class="num">A month</th></tr></thead>
<tbody>{rows}</tbody>
<tfoot><tr class="total"><th scope="row">Total</th><td class="wide-only"></td><td class="wide-only"></td><td class="wide-only"></td><td class="num">{}</td></tr></tfoot>
</table></div>"#,
            format_money(monthly)
        ),
    ));
    document(&Page {
        title: "Recurring",
        lede: format!("Active recurring payments as of {}.", long(on)),
        sections,
    })
}
