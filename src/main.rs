mod activity;
mod backup;
mod cards;
mod cli;
mod command;
mod constraint;
mod csv;
mod dates;
mod db;
mod error;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod household;
mod import;
mod init;
mod lines;
mod money;
mod notes;
mod on;
mod present;
mod recategorize;
mod records;
mod recurring;
mod registry;
mod render;
mod schema;
mod search;
mod sql;
mod suggest;
mod views;

use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use cli::Layout;
use error::{Error, Result};

fn main() -> ExitCode {
    let layout = if std::io::stdout().is_terminal() {
        Layout::Pretty
    } else {
        Layout::Compact
    };
    let today = jiff::ZonedDateTime::now().date();
    match cli::run(std::env::args_os(), layout, today, default_database) {
        Ok(text) => {
            std::io::stdout().write_all(text.as_bytes()).ok();
            ExitCode::SUCCESS
        }
        Err(error) => {
            writeln!(std::io::stderr(), "{error}").ok();
            ExitCode::from(error.exit_code())
        }
    }
}

fn default_database() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("BEKA_DB").filter(|path| !path.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    dirs::data_dir()
        .map(|dir| dir.join("beka").join("beka.db"))
        .ok_or_else(|| {
            Error::failed("There's no data folder on this system; pass --db or set BEKA_DB.")
        })
}
