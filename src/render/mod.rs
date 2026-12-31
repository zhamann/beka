mod columns;
mod flow;
mod fonts;
mod income;
mod overview;
mod page;
mod recurring;
mod spending;
#[cfg(test)]
mod tests;

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::Path;

use serde_json::{Value, json};

use crate::command::{Command, Context, Field, Handler, Input, Kind};
use crate::error::{Error, Result};
use crate::{on, views};

const VIEWS: &[&str] = &["overview", "spending", "income", "recurring"];

pub fn command() -> Command {
    views::monthly(
        Command::new(
            "render",
            "Draw a view (overview, spending, income or recurring) as one self-contained HTML page with charts, for a person to read in a browser. Use it whenever a person wants to see a view or a chart of one, and show them the page instead of drawing your own. It takes the same --on, --from and --to as the JSON view, and prints the file it wrote.",
            Handler::Read(Box::new(render)),
        )
        .keywords(&[
            "html", "page", "report", "chart", "charts", "graph", "picture", "visual", "share",
            "print", "file", "browser", "show", "draw", "see", "view", "visualize", "diagram",
            "breakdown", "spending", "income", "overview", "recurring",
        ])
        .field(Field::positional(
            "view",
            Kind::Choice(VIEWS),
            "Which view to draw: overview, spending, income or recurring.",
        ))
        .field(Field::flag("out", Kind::Text, "The HTML file to write.").required())
        .field(Field::flag(
            "force",
            Kind::Switch,
            "Replace the file if it already exists.",
        )),
    )
}

fn render(context: &Context, input: &Input) -> Result<Value> {
    let html = match input.text("view").unwrap_or_default() {
        "spending" => spending::page(&views::spending::spending(context, input)?),
        "income" => income::page(&views::income::income(context, input)?),
        "recurring" => recurring::page(
            &crate::recurring::list(context, input)?,
            on::day(context, input),
        ),
        _ => overview::page(&views::overview::overview(context, input)?),
    };
    let path = Path::new(input.text("out").unwrap_or_default());
    write(path, &html, input.switch("force"))?;
    Ok(json!({ "file": std::path::absolute(path)?.display().to_string() }))
}

fn write(path: &Path, html: &str, force: bool) -> Result<()> {
    let mut options = OpenOptions::new();
    options.write(true);
    if force {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    let mut file = options.open(path).map_err(|error| match error.kind() {
        ErrorKind::AlreadyExists => Error::failed(format!(
            "{} already exists. Add --force to replace it.",
            path.display()
        )),
        _ => Error::from(error),
    })?;
    file.write_all(html.as_bytes())?;
    Ok(())
}
