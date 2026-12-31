use jiff::civil::Date;

use super::fonts;
use crate::dates::Month;
use crate::money::format_money;

#[derive(Clone, Copy)]
pub enum Stream {
    Income,
    Recurring,
    Spending,
    LeftOver,
}

impl Stream {
    pub fn tone(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Recurring => "recurring",
            Self::Spending => "spending",
            Self::LeftOver => "left-over",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Income => "Income",
            Self::Recurring => "Recurring",
            Self::Spending => "Spending",
            Self::LeftOver => "Left over",
        }
    }
}

const STYLE: &str = include_str!("../../assets/page.css");

const MARK: &str = r#"<svg class="mark" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 16.5c0-6 2.7-10 6-10s6 4 6 10"/><path d="M3.5 16.5h17M3.5 20h17"/></svg>"#;

pub const CATEGORY_HUES: usize = 8;

pub struct Page<'a> {
    pub title: &'a str,
    pub lede: String,
    pub sections: Vec<String>,
}

pub fn document(page: &Page) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Beka: {title}</title>
<style>
{fonts}{STYLE}</style>
</head>
<body>
<main class="page">
<header class="masthead">
<p class="brand">{MARK}Beka</p>
<h1>{title}</h1>
<p class="lede">{lede}</p>
</header>
{sections}
</main>
</body>
</html>
"#,
        title = escape(page.title),
        fonts = fonts::faces(),
        lede = escape(&page.lede),
        sections = page.sections.join("\n"),
    )
}

pub fn sheet(title: &str, note: &str, body: &str) -> String {
    let note = if note.is_empty() {
        String::new()
    } else {
        format!("\n<p>{}</p>", escape(note))
    };
    format!(
        "<section class=\"sheet\">\n<header>\n<h2>{}</h2>{note}\n</header>\n{body}\n</section>",
        escape(title)
    )
}

pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

pub fn incoming(cents: i64) -> String {
    format!("<span class=\"income\">{}</span>", format_money(cents))
}

pub fn long(date: Date) -> String {
    date.strftime("%B %-d, %Y").to_string()
}

pub fn period(first: Month, last: Month) -> String {
    if first == last {
        first.name()
    } else {
        format!("{} to {}", first.name(), last.name())
    }
}

pub fn monthly_lede(mut months: impl Iterator<Item = Month>, on: Date) -> String {
    let first = months.next().unwrap_or(Month::of(on));
    let last = months.last().unwrap_or(first);
    format!("{}, as of {}.", period(first, last), long(on))
}

pub fn month_head(month: Month, on: Date) -> String {
    let so_far = if month == Month::of(on) {
        " <span class=\"muted\">so far</span>"
    } else {
        ""
    };
    format!("{}{so_far}", month.name())
}

pub fn category_hue(index: usize) -> String {
    if index < CATEGORY_HUES {
        format!("var(--category-{})", index + 1)
    } else {
        "var(--neutral)".to_string()
    }
}

pub fn share(part: i64, whole: i64) -> String {
    if whole <= 0 {
        return String::new();
    }
    let percent = (part as f64 / whole as f64 * 100.0).round();
    if percent < 1.0 {
        "under 1%".to_string()
    } else {
        format!("{percent}%")
    }
}

pub fn plural(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        format!("1 {one}")
    } else {
        format!("{count} {many}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_what_html_would_read_as_markup() {
        assert_eq!(
            escape(r#"Tom & Jerry's <b>"diner"</b>"#),
            "Tom &amp; Jerry&#39;s &lt;b&gt;&quot;diner&quot;&lt;/b&gt;"
        );
    }

    #[test]
    fn names_a_period_of_months() {
        let month = |text| Month::parse(text).unwrap();
        assert_eq!(
            period(month("2025-11"), month("2026-11")),
            "November 2025 to November 2026"
        );
        assert_eq!(period(month("2026-11"), month("2026-11")), "November 2026");
    }

    #[test]
    fn shares_round_and_never_show_zero() {
        assert_eq!(share(2846, 10211), "28%");
        assert_eq!(share(1, 1000), "under 1%");
        assert_eq!(share(1, 0), "");
    }
}
