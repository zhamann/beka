use std::path::Path;

use serde_json::Value;

use super::page::escape;
use crate::household::{Household, ON, cents};
use crate::money::format_money;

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

fn render(household: &Household, file: &Path, args: &[&str]) -> String {
    let mut full = vec!["render"];
    full.extend_from_slice(args);
    full.extend(["--out", file.to_str().unwrap()]);
    let shown = household.run(&full);
    assert_eq!(
        shown["file"],
        std::path::absolute(file).unwrap().display().to_string()
    );
    let html = std::fs::read_to_string(file).unwrap();
    assert_well_formed(&html);
    assert_offline(&html);
    html
}

fn money(value: &Value) -> String {
    format_money(cents(value))
}

fn assert_shows(html: &str, expected: &[String]) {
    for text in expected {
        assert!(html.contains(text.as_str()), "missing {text}");
    }
}

#[test]
fn renders_each_view_of_the_made_up_household() {
    let household = Household::paid();
    let dir = tempfile::tempdir().unwrap();
    let page = |name: &str, args: &[&str]| {
        let mut all = vec![name, "--on", ON];
        all.extend_from_slice(args);
        let html = render(&household, &dir.path().join(format!("{name}.html")), &all);
        let mut view = vec![name, "--on", ON];
        view.extend_from_slice(args);
        (html, household.run(&view))
    };

    let (html, view) = page("overview", &[]);
    let average = &view["average"];
    assert_shows(
        &html,
        &[
            "<h1>Overview</h1>".to_string(),
            "November 2025 to November 2026, as of November 6, 2026.".to_string(),
            "$5,809.86".to_string(),
            money(&average["income"]),
            money(&average["recurring"]),
            money(&view["months"][0]["left_over"]),
        ],
    );
    assert!(!html.contains("Paystubs"));

    let (html, view) = page("spending", &["--from", "2026-05"]);
    let first = &view["categories"][0];
    assert_shows(
        &html,
        &[
            "<h1>Spending</h1>".to_string(),
            "May 2026 to November 2026".to_string(),
            first["name"].as_str().unwrap().to_string(),
            money(&first["average"]["total"]),
            money(&view["totals"]["average"]["total"]),
            "background:var(--category-1)".to_string(),
        ],
    );

    let (html, view) = page("income", &[]);
    let october = &view["months"][11];
    assert_shows(
        &html,
        &[
            "<h2>October 2026</h2>".to_string(),
            format!("<span class=\"income\">{}</span>", money(&october["total"])),
            money(&october["paystubs"][0]["gross"]),
            "Federal income tax".to_string(),
            "Riverside Clinic".to_string(),
            "Brightline Logistics".to_string(),
        ],
    );

    let (html, view) = page("recurring", &[]);
    let payments = view.as_array().unwrap();
    let monthly: i64 = payments
        .iter()
        .map(|payment| cents(&payment["monthly"]))
        .sum();
    assert_shows(
        &html,
        &[format_money(monthly), "Lakeview Mortgage".to_string()],
    );
    assert!(!html.contains("Did these end?"));
}

#[test]
fn marks_overdue_payments() {
    let household = Household::whole();
    let dir = tempfile::tempdir().unwrap();
    let later = "2027-01-20";
    let late: Vec<Value> = household
        .run(&["recurring", "--on", later])
        .as_array()
        .unwrap()
        .iter()
        .filter(|payment| payment["overdue"] == true)
        .map(|payment| payment["name"].clone())
        .collect();
    assert!(!late.is_empty());
    let html = render(
        &household,
        &dir.path().join("recurring.html"),
        &["recurring", "--on", later],
    );
    let warned = &html[html.find("Did these end?").unwrap()..];
    for name in late {
        assert!(warned.contains(&escape(name.as_str().unwrap())), "{name}");
    }
}

#[test]
fn refuses_to_overwrite_without_force() {
    let household = Household::with_checking();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("page.html");
    std::fs::write(&file, "mine").unwrap();
    let path = file.to_str().unwrap();
    let (code, message) = household.fail(&["render", "overview", "--out", path]);
    assert_eq!(
        (code, message),
        (
            1,
            format!("{path} already exists. Add --force to replace it.")
        )
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "mine");
    household.run(&["render", "overview", "--out", path, "--force"]);
    assert_well_formed(&std::fs::read_to_string(&file).unwrap());
}

#[test]
fn renders_an_empty_household() {
    let household = Household::with_checking();
    let dir = tempfile::tempdir().unwrap();
    for view in ["overview", "spending", "income", "recurring"] {
        let html = render(
            &household,
            &dir.path().join(format!("{view}.html")),
            &[view, "--on", ON],
        );
        assert!(html.contains("as of November 6, 2026."), "{view}");
    }
}

#[test]
fn shares_the_view_flags() {
    let household = Household::with_checking();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("page.html");
    let (code, message) = household.fail(&[
        "render",
        "spending",
        "--from",
        "2026-13",
        "--out",
        file.to_str().unwrap(),
    ]);
    assert_eq!(code, 2);
    assert_eq!(message, "\"2026-13\" isn't a month written YYYY-MM.");
    assert!(!file.exists());
}
