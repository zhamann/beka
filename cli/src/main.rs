use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let outcome = beka::run(std::env::args_os(), default_database);
    let _ = std::io::stdout().write_all(outcome.stdout.as_bytes());
    let _ = std::io::stderr().write_all(outcome.stderr.as_bytes());
    ExitCode::from(u8::try_from(outcome.code).unwrap_or(1))
}

fn default_database() -> Result<PathBuf, beka::Error> {
    if let Some(path) = std::env::var_os("BEKA_DB").filter(|path| !path.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    dirs::data_dir()
        .map(|dir| dir.join("beka").join("beka.db"))
        .ok_or_else(|| {
            beka::Error::failed("There's no data folder on this system; pass --db or set BEKA_DB.")
        })
}
