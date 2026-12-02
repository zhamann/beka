use super::page::{escape, incoming, share};
use crate::money::format_money;

const FULL: f64 = 224.0;
const GAP: f64 = 12.0;
const SLOT: f64 = 72.0;

pub struct Part<'a> {
    pub label: &'a str,
    pub cents: i64,
    pub tone: &'a str,
}

struct Node<'a> {
    part: &'a Part<'a>,
    top: f64,
    height: f64,
    slot: f64,
}

fn band(from: f64, to: f64, size: f64) -> String {
    format!(
        "M0,{from:.1} C50,{from:.1} 50,{to:.1} 100,{to:.1} L100,{:.1} C50,{:.1} 50,{:.1} 0,{:.1} Z",
        to + size,
        to + size,
        from + size,
        from + size
    )
}

fn stack<'a>(parts: &[&'a Part<'a>], scale: f64) -> (Vec<Node<'a>>, f64) {
    let mut top = 0.0;
    let nodes = parts
        .iter()
        .map(|part| {
            let height = part.cents as f64 * scale;
            let slot = height.max(SLOT);
            let node = Node {
                part,
                top: top + (slot - height) / 2.0,
                height,
                slot,
            };
            top += slot + GAP;
            node
        })
        .collect();
    (nodes, (top - GAP).max(0.0))
}

pub fn flow(income: i64, parts: &[Part]) -> String {
    let shown: Vec<&Part> = parts.iter().filter(|part| part.cents > 0).collect();
    let total = income.max(shown.iter().map(|part| part.cents).sum());
    if total <= 0 {
        return String::new();
    }
    let scale = FULL / total as f64;
    let income_height = income.max(0) as f64 * scale;
    let (nodes, stacked) = stack(&shown, scale);
    let height = stacked.max(income_height);
    let offset = (height - stacked) / 2.0;
    let income_top = (height - income_height) / 2.0;
    let mut out = income_top;
    let mut unspent = income_height;
    let mut bands = String::new();
    let mut bars = String::new();
    let mut labels = String::new();
    for node in &nodes {
        let size = node.height.min(unspent);
        let tone = node.part.tone;
        bands.push_str(&format!(
            "<path class=\"fill-{tone}\" d=\"{}\"/>",
            band(out, offset + node.top, size)
        ));
        out += size;
        unspent -= size;
        bars.push_str(&format!(
            "<span class=\"bg-{tone}\" style=\"top:{:.1}px;height:{:.1}px\"></span>",
            offset + node.top,
            node.height.max(2.0)
        ));
        let size_class = if tone == "left-over" { " lead" } else { "" };
        labels.push_str(&format!(
            "<li style=\"height:{:.1}px\"><span class=\"label\">{} <span class=\"share\">{}</span></span><span class=\"figure{size_class}\">{}</span></li>",
            node.slot,
            escape(node.part.label),
            share(node.part.cents, income),
            format_money(node.part.cents)
        ));
    }
    format!(
        r#"<div class="flow">
<p class="flow-income"><span class="label">Income</span><span class="figure">{income_figure}</span></p>
<div class="flow-grid" style="height:{height:.1}px">
<div class="flow-bar" aria-hidden="true"><span class="bg-income" style="top:{income_top:.1}px;height:{income_height:.1}px"></span></div>
<svg viewBox="0 0 100 {height:.1}" preserveAspectRatio="none" aria-hidden="true">{bands}</svg>
<div class="flow-bar" aria-hidden="true">{bars}</div>
<ul class="flow-labels" aria-label="Where it goes">{labels}</ul>
</div>
</div>"#,
        income_figure = incoming(income),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_a_band_for_each_part_that_got_money() {
        let parts = [
            Part {
                label: "Recurring",
                cents: 300,
                tone: "recurring",
            },
            Part {
                label: "Spending",
                cents: 0,
                tone: "spending",
            },
            Part {
                label: "Left over",
                cents: 700,
                tone: "left-over",
            },
        ];
        let drawn = flow(1000, &parts);
        assert_eq!(drawn.matches("<path").count(), 2);
        assert!(drawn.contains("Recurring <span class=\"share\">30%</span>"));
        assert!(!drawn.contains("Spending"));
    }

    #[test]
    fn draws_nothing_without_money() {
        assert_eq!(flow(0, &[]), "");
    }
}
