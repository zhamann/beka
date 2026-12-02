use serde_json::Value;

use super::page::{
    CATEGORY_HUES, Page, category_hue, cents, date, document, escape, items, month, monthly_lede,
    plural, share, sheet, text,
};
use crate::dates::Month;
use crate::money::format_money;

struct Spent {
    total: i64,
    recurring: i64,
}

impl Spent {
    fn read(shown: &Value) -> Self {
        Self {
            total: cents(&shown["total"]),
            recurring: cents(&shown["recurring"]),
        }
    }
}

struct Category {
    name: String,
    hue: String,
    by_month: Vec<Spent>,
    average: Spent,
}

impl Category {
    fn read(shown: &Value, months: &[Month], hue: String) -> Self {
        Self {
            name: text(&shown["name"]).to_string(),
            hue,
            by_month: months
                .iter()
                .map(|month| Spent::read(&shown["by_month"][month.to_string()]))
                .collect(),
            average: Spent::read(&shown["average"]),
        }
    }

    fn swatch(&self) -> String {
        format!(
            "<span class=\"swatch\" style=\"background:{}\"></span>",
            self.hue
        )
    }
}

fn strip(categories: &[Category], whole: i64) -> String {
    let (named, rest) = categories.split_at(categories.len().min(CATEGORY_HUES));
    let others = rest
        .iter()
        .map(|category| category.average.total.max(0))
        .sum::<i64>();
    let others_label = plural(rest.len(), "more category", "more categories");
    let parts: Vec<(&str, i64, &str)> = named
        .iter()
        .map(|category| {
            (
                category.name.as_str(),
                category.average.total,
                category.hue.as_str(),
            )
        })
        .chain((others > 0).then_some((others_label.as_str(), others, "var(--neutral)")))
        .filter(|(_, amount, _)| *amount > 0)
        .collect();
    let described = parts
        .iter()
        .map(|(name, amount, _)| format!("{name} {}", share(*amount, whole)))
        .collect::<Vec<_>>()
        .join(", ");
    let pieces: String = parts
        .iter()
        .map(|(_, amount, hue)| {
            format!("<span style=\"flex-grow:{amount};background:{hue}\"></span>")
        })
        .collect();
    let legend: String = parts
        .iter()
        .map(|(name, amount, hue)| {
            format!(
                "<li><span class=\"swatch\" style=\"background:{hue}\"></span>{}<span class=\"muted\">{}</span></li>",
                escape(name),
                share(*amount, whole)
            )
        })
        .collect();
    format!(
        "<div class=\"strip\" role=\"img\" aria-label=\"{}\">{pieces}</div>\n<ul class=\"legend\" aria-hidden=\"true\">{legend}</ul>",
        escape(&described)
    )
}

fn typical(categories: &[Category], totals: &Spent, complete: usize) -> String {
    if complete == 0 || totals.total <= 0 {
        return sheet(
            "A typical month",
            "There's no complete month with spending yet.",
            "",
        );
    }
    sheet(
        "A typical month",
        &format!(
            "The average of {}, recurring payments included.",
            plural(complete, "complete month", "complete months")
        ),
        &format!(
            "<p class=\"headline\"><span class=\"figure big\">{}</span><span class=\"muted\">a month, {} of it recurring</span></p>\n{}",
            format_money(totals.total),
            format_money(totals.recurring),
            strip(categories, totals.total)
        ),
    )
}

fn recurring_note(spent: &Spent) -> String {
    match spent.recurring {
        0 => String::new(),
        part if part == spent.total => "All recurring".to_string(),
        part => format!("{} recurring", format_money(part)),
    }
}

fn by_category(categories: &[Category]) -> String {
    let largest = categories
        .iter()
        .map(|category| category.average.total)
        .max()
        .unwrap_or(0)
        .max(1);
    let rows: String = categories
        .iter()
        .map(|category| {
            let width = category.average.total.max(0) as f64 / largest as f64 * 100.0;
            format!(
                r#"<li>
<div class="bar-head"><span class="name">{swatch}{name}</span><span class="num">{amount}</span></div>
<div class="track"><span style="width:{width:.2}%;background:{hue}"></span></div>
<p class="muted">{note}</p>
</li>"#,
                swatch = category.swatch(),
                name = escape(&category.name),
                amount = format_money(category.average.total),
                hue = category.hue,
                note = recurring_note(&category.average),
            )
        })
        .collect();
    sheet(
        "By category",
        "Each category's monthly average, largest first.",
        &format!("<ol class=\"bars\">{rows}</ol>"),
    )
}

fn cell(cents: i64) -> String {
    if cents == 0 {
        "<td class=\"num muted\">\u{2014}</td>".to_string()
    } else {
        format!("<td class=\"num\">{}</td>", format_money(cents))
    }
}

fn row(head: &str, by_month: &[Spent], average: &Spent, class: &str) -> String {
    let cells: String = by_month.iter().map(|spent| cell(spent.total)).collect();
    format!(
        "<tr{class}><th scope=\"row\" class=\"sticky\">{head}</th>{cells}<td class=\"num average\">{}</td></tr>",
        format_money(average.total)
    )
}

fn month_by_month(
    categories: &[Category],
    months: &[Month],
    current: Option<Month>,
    totals: (&[Spent], &Spent),
) -> String {
    let heads: String = months
        .iter()
        .map(|month| {
            let note = if Some(*month) == current {
                "so far"
            } else {
                ""
            };
            format!(
                "<th scope=\"col\" class=\"num\">{} <small>{}</small><small class=\"muted\">{note}</small></th>",
                month.abbreviation(),
                month.year
            )
        })
        .collect();
    let rows: String = categories
        .iter()
        .map(|category| {
            row(
                &format!("{}{}", category.swatch(), escape(&category.name)),
                &category.by_month,
                &category.average,
                "",
            )
        })
        .collect();
    let total = row("Total", totals.0, totals.1, " class=\"total\"");
    sheet(
        "Month by month",
        "Every category in every month. The average leaves out the month in progress.",
        &format!(
            r#"<div class="table-wrap"><table class="wide">
<thead><tr><th scope="col" class="sticky">Category</th>{heads}<th scope="col" class="num average">Average</th></tr></thead>
<tbody>{rows}</tbody>
<tfoot>{total}</tfoot>
</table></div>"#
        ),
    )
}

pub fn page(view: &Value) -> String {
    let months: Vec<Month> = items(&view["months"]).iter().filter_map(month).collect();
    let current = month(&view["current_month"]);
    let categories: Vec<Category> = items(&view["categories"])
        .iter()
        .enumerate()
        .map(|(index, shown)| Category::read(shown, &months, category_hue(index)))
        .collect();
    let totals: Vec<Spent> = months
        .iter()
        .map(|month| Spent::read(&view["totals"]["by_month"][month.to_string()]))
        .collect();
    let average = Spent::read(&view["totals"]["average"]);
    let complete = months
        .iter()
        .filter(|month| Some(**month) != current)
        .count();
    let sections = if categories.is_empty() {
        vec![sheet(
            "Nothing spent",
            "There's no spending in these months.",
            "",
        )]
    } else {
        vec![
            typical(&categories, &average, complete),
            by_category(&categories),
            month_by_month(&categories, &months, current, (&totals, &average)),
        ]
    };
    document(&Page {
        title: "Spending",
        lede: monthly_lede(&months, date(&view["on"])),
        sections,
    })
}
