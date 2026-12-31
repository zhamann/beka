use super::page::{
    CATEGORY_HUES, Page, category_hue, document, escape, monthly_lede, plural, share, sheet,
};
use crate::money::format_money;
use crate::views::spending::{Category, Spending, Spent, Spread};

fn swatch(hue: &str) -> String {
    format!("<span class=\"swatch\" style=\"background:{hue}\"></span>")
}

fn strip(categories: &[Category], whole: i64) -> String {
    let (named, rest) = categories.split_at(categories.len().min(CATEGORY_HUES));
    let others: i64 = rest
        .iter()
        .map(|category| category.spread.average.total.max(0))
        .sum();
    let others_label = plural(rest.len(), "more category", "more categories");
    let parts: Vec<(&str, i64, String)> = named
        .iter()
        .map(|category| (category.name.as_str(), category.spread.average.total))
        .chain([(others_label.as_str(), others)])
        .enumerate()
        .filter(|(_, (_, amount))| *amount > 0)
        .map(|(index, (name, amount))| (name, amount, category_hue(index)))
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
                "<li>{}{}<span class=\"muted\">{}</span></li>",
                swatch(hue),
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
        .map(|category| category.spread.average.total)
        .max()
        .unwrap_or(0)
        .max(1);
    let rows: String = categories
        .iter()
        .enumerate()
        .map(|(index, category)| {
            let average = &category.spread.average;
            let hue = category_hue(index);
            let width = average.total.max(0) as f64 / largest as f64 * 100.0;
            format!(
                r#"<li>
<div class="bar-head"><span class="name">{swatch}{name}</span><span class="num">{amount}</span></div>
<div class="track"><span style="width:{width:.2}%;background:{hue}"></span></div>
<p class="muted">{note}</p>
</li>"#,
                swatch = swatch(&hue),
                name = escape(&category.name),
                amount = format_money(average.total),
                note = recurring_note(average),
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

fn row(head: &str, spread: &Spread, class: &str) -> String {
    let cells: String = spread
        .by_month
        .values()
        .map(|spent| cell(spent.total))
        .collect();
    format!(
        "<tr{class}><th scope=\"row\" class=\"sticky\">{head}</th>{cells}<td class=\"num average\">{}</td></tr>",
        format_money(spread.average.total)
    )
}

fn month_by_month(view: &Spending) -> String {
    let heads: String = view
        .months
        .iter()
        .map(|month| {
            let note = if Some(*month) == view.current_month {
                "so far"
            } else {
                ""
            };
            format!(
                "<th scope=\"col\" class=\"num\">{}<small class=\"muted\">{note}</small></th>",
                month.first.strftime("%b <small>%Y</small>")
            )
        })
        .collect();
    let rows: String = view
        .categories
        .iter()
        .enumerate()
        .map(|(index, category)| {
            let swatch = swatch(&category_hue(index));
            let head = format!("{swatch}{}", escape(&category.name));
            row(&head, &category.spread, "")
        })
        .collect();
    let total = row("Total", &view.totals, " class=\"total\"");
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

pub fn page(view: &Spending) -> String {
    let complete = view
        .months
        .iter()
        .filter(|month| Some(**month) != view.current_month)
        .count();
    let sections = if view.categories.is_empty() {
        vec![sheet(
            "Nothing spent",
            "There's no spending in these months.",
            "",
        )]
    } else {
        vec![
            typical(&view.categories, &view.totals.average, complete),
            by_category(&view.categories),
            month_by_month(view),
        ]
    };
    document(&Page {
        title: "Spending",
        lede: monthly_lede(view.months.iter().copied(), view.on),
        sections,
    })
}
