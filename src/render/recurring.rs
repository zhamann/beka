use jiff::civil::Date;

use super::page::{Page, document, escape, long, plural, sheet};
use crate::money::format_money;
use crate::recurring::payments::Standing;

const OVERDUE: &str = "<span class=\"badge\">Overdue</span>";

fn when(day: Option<Date>, on: Date) -> String {
    let Some(day) = day else {
        return "\u{2014}".to_string();
    };
    let format = if day.year() == on.year() {
        "%b %-d"
    } else {
        "%b %-d, %Y"
    };
    day.strftime(format).to_string()
}

fn details(payment: &Standing) -> String {
    let kind = match &payment.card {
        Some(_) => Some("Card fee"),
        None => payment.category.as_deref(),
    };
    let mut parts = vec![format!("{:?}", payment.frequency)];
    parts.extend(
        [kind, payment.account.as_deref()]
            .into_iter()
            .flatten()
            .map(String::from),
    );
    escape(&parts.join(", "))
}

fn row(payment: &Standing, on: Date) -> String {
    let next = when(payment.next_charge, on);
    let (class, next) = if payment.overdue {
        (" class=\"overdue\"", format!("{next} {OVERDUE}"))
    } else {
        ("", next)
    };
    format!(
        r#"<tr{class}><th scope="row" class="stack"><span class="name">{name}</span><span class="muted">{details}</span><span class="muted narrow-only">Next {next}</span></th><td class="wide-only">{last}</td><td class="wide-only">{next}</td><td class="num wide-only">{amount}</td><td class="num">{monthly}</td></tr>"#,
        name = escape(&payment.name),
        details = details(payment),
        last = when(payment.last_charge, on),
        amount = format_money(payment.amount),
        monthly = format_money(payment.monthly),
    )
}

pub fn page(payments: &[Standing], on: Date) -> String {
    let monthly = payments.iter().map(|payment| payment.monthly).sum();
    let late: String = payments
        .iter()
        .filter(|payment| payment.overdue)
        .map(|payment| {
            format!(
                "<li><span class=\"stack\"><span class=\"name\">{}</span><span class=\"muted\">Last charged {}</span></span>{OVERDUE}</li>",
                escape(&payment.name),
                when(payment.last_charge, on)
            )
        })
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
        sections.push(sheet(
            "Did these end?",
            "Their expected charges haven't shown up.",
            &format!("<ul class=\"statement\">{late}</ul>"),
        ));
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
