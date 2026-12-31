use super::page::Stream;
use crate::dates::Month;
use crate::money::format_whole_dollars;

const SLOT: f64 = 10.0;
const INSET: f64 = 1.5;
const BETWEEN: f64 = 0.5;

type Bar = Vec<(Stream, i64)>;

pub struct Column {
    pub month: Month,
    pub complete: bool,
    pub bars: Vec<Bar>,
}

fn height(bar: &Bar) -> i64 {
    bar.iter().map(|(_, cents)| (*cents).max(0)).sum()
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

fn tick(index: usize, column: &Column) -> String {
    let month = column.month;
    let label = if index == 0 || month.first.month() == 1 {
        "%b<small>%Y</small>"
    } else {
        "%b"
    };
    let note = if column.complete { "" } else { " so far" };
    format!(
        "<span title=\"{}{note}\">{}</span>",
        month.name(),
        month.first.strftime(label)
    )
}

fn stacked(column: &Column, bar: &Bar, x: f64, width: f64, top: f64) -> String {
    let partial = if column.complete { "" } else { " partial" };
    let mut floor = 0.0;
    bar.iter()
        .filter(|(_, cents)| *cents > 0)
        .map(|(stream, cents)| {
            let size = *cents as f64 / top * 100.0;
            let y = 100.0 - floor - size;
            floor += size;
            format!(
                "<rect class=\"fill-{}{partial}\" x=\"{x:.2}\" y=\"{y:.2}\" width=\"{width:.2}\" height=\"{size:.2}\"/>",
                stream.tone()
            )
        })
        .collect()
}

fn rects(columns: &[Column], top: f64) -> String {
    let mut drawn = String::new();
    for (index, column) in columns.iter().enumerate() {
        let count = column.bars.len().max(1) as f64;
        let width = (SLOT - 2.0 * INSET - BETWEEN * (count - 1.0)) / count;
        for (place, bar) in column.bars.iter().enumerate() {
            let x = index as f64 * SLOT + INSET + place as f64 * (width + BETWEEN);
            drawn.push_str(&stacked(column, bar, x, width, top));
        }
    }
    drawn
}

pub fn columns(columns: &[Column], streams: &[Stream], label: &str) -> String {
    let most = columns
        .iter()
        .flat_map(|column| column.bars.iter().map(height))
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
    let legend: String = streams
        .iter()
        .map(|stream| {
            format!(
                "<li><span class=\"swatch bg-{}\"></span>{}</li>",
                stream.tone(),
                stream.label()
            )
        })
        .collect();
    let ticks: String = columns
        .iter()
        .enumerate()
        .map(|(index, column)| tick(index, column))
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
                complete: true,
                bars: vec![vec![(Stream::Recurring, 300), (Stream::Spending, 100)]],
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
