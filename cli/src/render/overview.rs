use serde_json::Value;

use super::columns::{Column, Key, Segment, columns};
use super::flow::{Part, flow};
use super::page::{
    Page, cents, date, document, incoming, items, month, monthly_lede, plural, sheet,
};
use crate::dates::Month;
use crate::money::format_money;

struct Flow {
    month: Option<Month>,
    complete: bool,
    income: i64,
    recurring: i64,
    spending: i64,
    left_over: i64,
}

impl Flow {
    fn read(shown: &Value) -> Self {
        Self {
            month: month(&shown["month"]),
            complete: shown["complete"].as_bool().unwrap_or(true),
            income: cents(&shown["income"]),
            recurring: cents(&shown["recurring"]),
            spending: cents(&shown["spending"]),
            left_over: cents(&shown["left_over"]),
        }
    }

    fn row(&self, name: &str) -> String {
        format!(
            "<tr><th scope=\"row\" class=\"sticky\">{name}</th><td class=\"num\">{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td></tr>",
            incoming(self.income),
            format_money(self.recurring),
            format_money(self.spending),
            format_money(self.left_over)
        )
    }
}

fn statement(average: &Flow) -> String {
    let line = |tone: &str, label: &str, amount: String, class: &str| {
        format!(
            "<li class=\"{class}\"><span><span class=\"swatch bg-{tone}\"></span>{label}</span><span class=\"num\">{amount}</span></li>"
        )
    };
    [
        line("income", "Income", incoming(average.income), ""),
        line(
            "recurring",
            "Recurring payments",
            format_money(average.recurring),
            "",
        ),
        line(
            "spending",
            "Other spending",
            format_money(average.spending),
            "",
        ),
        line(
            "left-over",
            "Left over",
            format_money(average.left_over),
            "total",
        ),
    ]
    .concat()
}

fn typical(average: &Flow, count: usize) -> String {
    let drawn = flow(
        average.income,
        &[
            Part {
                label: "Recurring",
                cents: average.recurring,
                tone: "recurring",
            },
            Part {
                label: "Spending",
                cents: average.spending,
                tone: "spending",
            },
            Part {
                label: "Left over",
                cents: average.left_over,
                tone: "left-over",
            },
        ],
    );
    if count == 0 || drawn.is_empty() {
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
            plural(count, "complete month", "complete months")
        ),
        &format!(
            "<div class=\"split\">\n{drawn}\n<ul class=\"statement\">{}</ul>\n</div>",
            statement(average)
        ),
    )
}

fn by_month(months: &[Flow], average: &Flow, count: usize) -> String {
    let chart = columns(
        &months
            .iter()
            .filter_map(|flow| {
                Some(Column {
                    month: flow.month?,
                    partial: !flow.complete,
                    bars: vec![
                        vec![Segment {
                            cents: flow.income,
                            tone: "income",
                        }],
                        vec![
                            Segment {
                                cents: flow.recurring,
                                tone: "recurring",
                            },
                            Segment {
                                cents: flow.spending,
                                tone: "spending",
                            },
                        ],
                    ],
                })
            })
            .collect::<Vec<_>>(),
        &[
            Key {
                label: "Income",
                tone: "income",
            },
            Key {
                label: "Recurring",
                tone: "recurring",
            },
            Key {
                label: "Spending",
                tone: "spending",
            },
        ],
        "Income beside recurring payments and other spending, by month",
    );
    let rows: String = months
        .iter()
        .rev()
        .filter_map(|flow| {
            let month = flow.month?;
            let so_far = if flow.complete {
                ""
            } else {
                " <span class=\"muted\">so far</span>"
            };
            Some(flow.row(&format!("{}{so_far}", month.name())))
        })
        .collect();
    let average_row = if count == 0 {
        String::new()
    } else {
        format!(
            "<tfoot>{}</tfoot>",
            average.row(&format!("Average <span class=\"muted\">of {count}</span>"))
        )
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

pub fn page(view: &Value) -> String {
    let months: Vec<Flow> = items(&view["months"]).iter().map(Flow::read).collect();
    let average = Flow::read(&view["average"]);
    let count = view["average"]["months"].as_u64().unwrap_or(0) as usize;
    let shown: Vec<Month> = months.iter().filter_map(|flow| flow.month).collect();
    document(&Page {
        title: "Overview",
        lede: monthly_lede(&shown, date(&view["on"])),
        sections: vec![typical(&average, count), by_month(&months, &average, count)],
    })
}
