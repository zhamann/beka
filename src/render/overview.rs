use super::columns::{Column, columns};
use super::flow::flow;
use super::page::{Page, Stream, document, incoming, month_head, monthly_lede, plural, sheet};
use crate::money::format_money;
use crate::views::overview::{Average, Flow, MonthFlow, Overview};

fn row(head: &str, flow: &Flow) -> String {
    format!(
        "<tr><th scope=\"row\" class=\"sticky\">{head}</th><td class=\"num\">{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td></tr>",
        incoming(flow.income),
        format_money(flow.recurring),
        format_money(flow.spending),
        format_money(flow.left_over)
    )
}

fn statement(average: &Flow) -> String {
    [
        ("", Stream::Income, "Income", incoming(average.income)),
        (
            "",
            Stream::Recurring,
            "Recurring payments",
            format_money(average.recurring),
        ),
        (
            "",
            Stream::Spending,
            "Other spending",
            format_money(average.spending),
        ),
        (
            "total",
            Stream::LeftOver,
            "Left over",
            format_money(average.left_over),
        ),
    ]
    .map(|(class, stream, label, amount)| {
        format!(
            "<li class=\"{class}\"><span><span class=\"swatch bg-{}\"></span>{label}</span><span class=\"num\">{amount}</span></li>",
            stream.tone()
        )
    })
    .concat()
}

fn typical(
    Average {
        months,
        flow: average,
    }: &Average,
) -> String {
    let drawn = flow(
        average.income,
        &[
            (Stream::Recurring, average.recurring),
            (Stream::Spending, average.spending),
            (Stream::LeftOver, average.left_over),
        ],
    );
    if *months == 0 || drawn.is_empty() {
        return sheet(
            "A typical month",
            "There's no complete month with income or spending yet.",
            "",
        );
    }
    sheet(
        "A typical month",
        &format!(
            "The average of {}. Income is every transaction in an income category, paychecks included.",
            plural(*months, "complete month", "complete months")
        ),
        &format!(
            "<div class=\"split\">\n{drawn}\n<ul class=\"statement\">{}</ul>\n</div>",
            statement(average)
        ),
    )
}

fn by_month(months: &[MonthFlow], average: &Average) -> String {
    let drawn: Vec<Column> = months
        .iter()
        .map(
            |MonthFlow {
                 month,
                 complete,
                 flow,
             }| Column {
                month: *month,
                complete: *complete,
                bars: vec![
                    vec![(Stream::Income, flow.income)],
                    vec![
                        (Stream::Recurring, flow.recurring),
                        (Stream::Spending, flow.spending),
                    ],
                ],
            },
        )
        .collect();
    let chart = columns(
        &drawn,
        &[Stream::Income, Stream::Recurring, Stream::Spending],
        "Income beside recurring payments and other spending, by month",
    );
    let rows: String = months
        .iter()
        .rev()
        .map(|shown| row(&month_head(shown.month, shown.complete), &shown.flow))
        .collect();
    let average_row = match average.months {
        0 => String::new(),
        count => format!(
            "<tfoot>{}</tfoot>",
            row(
                &format!("Average <span class=\"muted\">of {count}</span>"),
                &average.flow
            )
        ),
    };
    sheet(
        "Month by month",
        "What came in each month beside what went out. The gap between them is what was left over.",
        &format!(
            r#"{chart}
<div class="table-wrap"><table>
<thead><tr><th scope="col" class="sticky">Month</th><th scope="col" class="num">Income</th><th scope="col" class="num">Recurring</th><th scope="col" class="num">Spending</th><th scope="col" class="num">Left over</th></tr></thead>
<tbody>{rows}</tbody>{average_row}
</table></div>"#
        ),
    )
}

pub fn page(view: &Overview) -> String {
    document(&Page {
        title: "Overview",
        lede: monthly_lede(view.months.iter().map(|shown| shown.month), view.on),
        sections: vec![
            typical(&view.average),
            by_month(&view.months, &view.average),
        ],
    })
}
