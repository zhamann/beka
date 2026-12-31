use crate::household::Household;

const VOID: [&str; 1] = ["meta"];

fn assert_well_formed(html: &str) {
    assert!(html.starts_with("<!doctype html>"));
    let mut open: Vec<String> = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        let after = &rest[start + 1..];
        let end = after.find('>').expect("a tag that never closes");
        let tag = &after[..end];
        rest = &after[end + 1..];
        if tag.starts_with('!') {
            continue;
        }
        if let Some(closing) = tag.strip_prefix('/') {
            assert_eq!(open.pop().as_deref(), Some(closing), "closing </{closing}>");
            continue;
        }
        let name = tag
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or_default()
            .to_string();
        if tag.ends_with('/') || VOID.contains(&name.as_str()) {
            continue;
        }
        if name == "style" {
            rest = &rest[rest.find("</style>").expect("a closed <style>")..];
        }
        open.push(name);
    }
    assert!(open.is_empty(), "never closed: {open:?}");
}

fn assert_offline(html: &str) {
    let mut outside = String::new();
    let mut rest = html;
    while let Some(start) = rest.find("url(") {
        outside.push_str(&rest[..start]);
        let inside = &rest[start..];
        assert!(inside.starts_with("url(data:"), "a url() that isn't inline");
        rest = &inside[inside.find(')').unwrap() + 1..];
    }
    outside.push_str(rest);
    for reference in ["http", "src=", "href=", "<link", "<script", "@import", "//"] {
        assert!(!outside.contains(reference), "found {reference}");
    }
}

fn render(household: &Household, view: &str) -> String {
    let file = household.path("page.html");
    let command = format!("render {view} --force --out {}", file.display());
    let shown = household.run(&command);
    let file = std::path::absolute(file).unwrap();
    assert_eq!(shown["file"], file.display().to_string());
    let html = std::fs::read_to_string(file).unwrap();
    assert_well_formed(&html);
    assert_offline(&html);
    html
}

#[test]
fn renders_each_view_of_the_made_up_household() {
    let household = Household::sample(&["household", "recurring", "paystubs"]);
    let cases: [(&str, &[&str]); 5] = [
        (
            "overview --on 2026-11-06",
            &[
                "<h1>Overview</h1>",
                "November 2025 to November 2026, as of November 6, 2026.",
                "Nov<small>2025</small>",
                "Jan<small>2026</small>",
                "$5,809.86",
            ],
        ),
        (
            "spending --from 2026-05 --on 2026-11-06",
            &[
                "<h1>Spending</h1>",
                "May 2026 to November 2026",
                "Loan Payment",
                "background:var(--category-1)",
                "Nov <small>2026</small><small class=\"muted\">so far</small>",
            ],
        ),
        (
            "income --on 2026-11-06",
            &[
                "<h2>October 2026</h2>",
                "Federal income tax",
                "The employer also paid 401(k) match",
                "Riverside Clinic",
                "Brightline Logistics",
            ],
        ),
        (
            "recurring --on 2026-11-06",
            &["Lakeview Mortgage", "Mar 15, 2027", "Yearly, Card fee"],
        ),
        (
            "recurring --on 2027-01-20",
            &["Did these end?", "class=\"overdue\""],
        ),
    ];
    for (view, expected) in cases {
        let html = render(&household, view);
        for text in expected {
            assert!(html.contains(text), "{view}: missing {text}");
        }
        assert_eq!(html.contains("Did these end?"), view.contains("2027"));
    }
}

#[test]
fn renders_an_empty_household() {
    let household = Household::with_checking();
    for view in ["overview", "spending", "income", "recurring"] {
        let html = render(&household, view);
        assert!(html.contains("as of November 6, 2026."), "{view}");
    }
}

#[test]
fn refuses_to_overwrite_without_force() {
    let household = Household::with_checking();
    let file = household.path("page.html");
    std::fs::write(&file, "mine").unwrap();
    let path = file.display();
    assert_eq!(
        household.fail(&format!("render overview --out {path}")),
        (
            1,
            format!("{path} already exists. Add --force to replace it.")
        )
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "mine");
}

#[test]
fn refuses_months_that_arent_months() {
    let household = Household::with_checking();
    let file = household.path("page.html");
    let command = format!("render spending --from 2026-13 --out {}", file.display());
    let message = "\"2026-13\" isn't a month written YYYY-MM.".to_string();
    assert_eq!(household.fail(&command), (2, message));
    assert!(!file.exists());
}
