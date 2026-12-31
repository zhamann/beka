use super::columns::{Column, columns};
use super::page::{
    Page, Stream, document, escape, incoming, month_head, monthly_lede, plural, sheet,
};
use crate::dates::Month;
use crate::lines::LineKind;
use crate::money::format_money;
use crate::views::income::{Income, MonthIncome, Paystubs, Source};

const WITHHELD: [(LineKind, &str); 3] = [
    (LineKind::PreTax, "Before tax"),
    (LineKind::Tax, "Taxes"),
    (LineKind::PostTax, "After tax"),
];

fn withheld(job: &Paystubs, kind: LineKind, heading: &str) -> String {
    let lines: String = job
        .lines
        .iter()
        .filter(|line| line.kind == kind)
        .map(|line| {
            format!(
                "<li><span class=\"indent\">{}</span><span class=\"num\">{}</span></li>",
                escape(&line.name),
                format_money(-line.amount)
            )
        })
        .collect();
    if lines.is_empty() {
        lines
    } else {
        format!("<li class=\"group\">{heading}</li>{lines}")
    }
}

fn stub(job: &Paystubs) -> String {
    let withheld: String = WITHHELD
        .into_iter()
        .map(|(kind, heading)| withheld(job, kind, heading))
        .collect();
    let employer: Vec<String> = job
        .lines
        .iter()
        .filter(|line| line.kind == LineKind::Employer)
        .map(|line| format!("{} {}", escape(&line.name), format_money(line.amount)))
        .collect();
    let employer = if employer.is_empty() {
        String::new()
    } else {
        format!(
            "<p class=\"muted\">The employer also paid {}.</p>",
            employer.join(", ")
        )
    };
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
        employer_name = escape(&job.job),
        member = escape(&job.member),
        count = plural(job.paystubs, "paystub", "paystubs"),
        gross = format_money(job.gross),
        net = incoming(job.net),
    )
}

fn sources(sources: &[Source], total: i64) -> String {
    if sources.is_empty() {
        return String::new();
    }
    let rows: String = sources
        .iter()
        .map(|source| {
            format!(
                "<li><span>{}<span class=\"muted\">, {}</span></span><span class=\"num\">{}</span></li>",
                escape(&source.merchant),
                plural(source.transactions, "deposit", "deposits"),
                incoming(source.amount)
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
        incoming(total)
    )
}

fn detail(shown: &MonthIncome, current: Month) -> String {
    let stubs = if shown.paystubs.is_empty() {
        String::new()
    } else {
        format!(
            "<header><h3>Paystubs</h3><p>What the paychecks were before taxes and deductions. Their net pay arrives as the deposits above, so it isn't added again.</p></header>\n<div class=\"cards\">{}</div>",
            shown.paystubs.iter().map(stub).collect::<String>()
        )
    };
    let so_far = if shown.month == current {
        " so far"
    } else {
        ""
    };
    sheet(
        &shown.month.name(),
        "",
        &format!(
            "<p class=\"headline\"><span class=\"figure big\">{}</span><span class=\"muted\">came in{so_far}</span></p>\n<div class=\"cards\">{}</div>\n{stubs}",
            incoming(shown.total),
            sources(&shown.sources, shown.total)
        ),
    )
}

fn row(class: &str, head: &str, total: i64) -> String {
    format!(
        "<tr{class}><th scope=\"row\">{head}</th><td class=\"num\">{}</td></tr>",
        incoming(total)
    )
}

fn by_month(months: &[MonthIncome], current: Month) -> String {
    let drawn: Vec<Column> = months
        .iter()
        .map(|shown| Column {
            month: shown.month,
            complete: shown.month != current,
            bars: vec![vec![(Stream::Income, shown.total)]],
        })
        .collect();
    let chart = columns(&drawn, &[Stream::Income], "Income by month");
    let rows: String = months
        .iter()
        .rev()
        .map(|shown| {
            let head = month_head(shown.month, shown.month != current);
            row("", &head, shown.total)
        })
        .collect();
    let total = row(
        " class=\"total\"",
        "Total",
        months.iter().map(|shown| shown.total).sum(),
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

pub fn page(view: &Income) -> String {
    let current = Month::of(view.on);
    let details = view
        .months
        .iter()
        .rev()
        .filter(|shown| !shown.paystubs.is_empty() || !shown.sources.is_empty())
        .map(|shown| detail(shown, current));
    document(&Page {
        title: "Income",
        lede: monthly_lede(view.months.iter().map(|shown| shown.month), view.on),
        sections: std::iter::once(by_month(&view.months, current))
            .chain(details)
            .collect(),
    })
}
