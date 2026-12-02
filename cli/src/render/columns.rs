use super::page::escape;
use crate::dates::Month;
use crate::money::format_whole_dollars;

const SLOT: f64 = 10.0;
const INSET: f64 = 1.5;
const BETWEEN: f64 = 0.5;

pub struct Segment<'a> {
    pub cents: i64,
    pub tone: &'a str,
}

pub struct Column<'a> {
    pub month: Month,
    pub partial: bool,
    pub bars: Vec<Vec<Segment<'a>>>,
}

pub struct Key<'a> {
    pub label: &'a str,
    pub tone: &'a str,
}

fn height(bar: &[Segment]) -> i64 {
    bar.iter().map(|segment| segment.cents.max(0)).sum()
}

fn step(most: i64) -> i64 {
    let rough = most as f64 / 4.0;
    let magnitude = 10f64.powf(rough.log10().floor());
    let nice = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|factor| factor * magnitude)
        .find(|candidate| *candidate >= rough)
        .unwrap_or(10.0 * magnitude);
    (nice.ceil() as i64).max(1)
}

fn tick(column: &Column, first: bool) -> String {
    let month = column.month;
    let year = if first || month.month == 1 {
        format!("<small>{}</small>", month.year)
    } else {
        String::new()
    };
    let note = if column.partial { " so far" } else { "" };
    format!(
        "<span title=\"{}{note}\">{}{year}</span>",
        month.name(),
        month.abbreviation()
    )
}

fn rects(columns: &[Column], top: f64) -> String {
    let mut drawn = String::new();
    for (index, column) in columns.iter().enumerate() {
        let count = column.bars.len().max(1) as f64;
        let width = (SLOT - 2.0 * INSET - BETWEEN * (count - 1.0)) / count;
        for (place, bar) in column.bars.iter().enumerate() {
            let x = index as f64 * SLOT + INSET + place as f64 * (width + BETWEEN);
            let mut floor = 0.0;
            for segment in bar.iter().filter(|segment| segment.cents > 0) {
                let size = segment.cents as f64 / top * 100.0;
                let partial = if column.partial { " partial" } else { "" };
                drawn.push_str(&format!(
                    "<rect class=\"fill-{}{partial}\" x=\"{x:.2}\" y=\"{:.2}\" width=\"{width:.2}\" height=\"{size:.2}\"/>",
                    segment.tone,
                    100.0 - floor - size,
                ));
                floor += size;
            }
        }
    }
    drawn
}

pub fn columns(columns: &[Column], keys: &[Key], label: &str) -> String {
    let most = columns
        .iter()
        .flat_map(|column| column.bars.iter().map(|bar| height(bar)))
        .max()
        .unwrap_or(0)
        .max(1);
    let step = step(most);
    let lines = most.div_euclid(step) + i64::from(most % step != 0);
    let top = (lines * step) as f64;
    let grid: String = (0..=lines)
        .map(|line| {
            format!(
                "<div class=\"gridline\" style=\"bottom:{:.2}%\"><span>{}</span></div>",
                (line * step) as f64 / top * 100.0,
                format_whole_dollars(line * step)
            )
        })
        .collect();
    let legend: String = keys
        .iter()
        .map(|key| {
            format!(
                "<li><span class=\"swatch bg-{}\"></span>{}</li>",
                key.tone,
                escape(key.label)
            )
        })
        .collect();
    let ticks: String = columns
        .iter()
        .enumerate()
        .map(|(index, column)| tick(column, index == 0))
        .collect();
    format!(
        r#"<figure class="columns" aria-label="{label}">
<ul class="legend">{legend}</ul>
<div class="plot">
{grid}
<svg viewBox="0 0 {width} 100" preserveAspectRatio="none" aria-hidden="true">{rects}</svg>
</div>
<div class="ticks" style="grid-template-columns:repeat({count},minmax(0,1fr))">{ticks}</div>
</figure>"#,
        label = escape(label),
        width = columns.len() as f64 * SLOT,
        rects = rects(columns, top),
        count = columns.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_the_grid_in_round_amounts() {
        let cases = [
            (1_221_000, 500_000),
            (1_000_000, 250_000),
            (95_000, 25_000),
            (1, 1),
        ];
        for (most, expected) in cases {
            assert_eq!(step(most), expected, "{most}");
        }
    }

    #[test]
    fn stacks_segments_from_the_bottom() {
        let month = Month::parse("2026-01").unwrap();
        let drawn = columns(
            &[Column {
                month,
                partial: false,
                bars: vec![vec![
                    Segment {
                        cents: 300,
                        tone: "recurring",
                    },
                    Segment {
                        cents: 100,
                        tone: "spending",
                    },
                ]],
            }],
            &[],
            "Spent",
        );
        assert!(
            drawn.contains(
                r#"class="fill-recurring" x="1.50" y="25.00" width="7.00" height="75.00""#
            )
        );
        assert!(
            drawn
                .contains(r#"class="fill-spending" x="1.50" y="0.00" width="7.00" height="25.00""#)
        );
        assert!(drawn.contains("Jan<small>2026</small>"));
    }
}
