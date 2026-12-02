use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rusqlite::backup::Backup;
use rusqlite::config::DbConfig;
use rusqlite::{Connection, OpenFlags};

use crate::error::{Error, Result};

pub const VERSION: i64 = 9;

pub const SIDECARS: [&str; 4] = ["", "-wal", "-shm", "-journal"];

pub fn snapshot(source: &Path, into: &Path) -> Result<()> {
    if !source.is_file() {
        return Err(Error::failed(format!(
            "No database at {}.",
            source.display()
        )));
    }
    if sidecar(source, "-journal").exists() {
        return Err(Error::failed(format!(
            "{} has an unfinished write in its -journal file. Open it with the web app once, then convert again.",
            source.display()
        )));
    }
    if sidecar(source, "-wal").exists() && sidecar(source, "-shm").exists() {
        through_sqlite(source, into)
    } else {
        copy_at_rest(source, into)
    }
}

fn through_sqlite(source: &Path, into: &Path) -> Result<()> {
    let old = Connection::open_with_flags(
        format!("{}?mode=ro&readonly_shm=1", uri(source)),
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    old.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)?;
    old.busy_timeout(Duration::from_secs(5))?;
    let mut copy = Connection::open(into)?;
    Backup::new(&old, &mut copy)?.run_to_completion(i32::MAX, Duration::from_millis(50), None)?;
    Ok(())
}

fn copy_at_rest(source: &Path, into: &Path) -> Result<()> {
    let before = stamps(source)?;
    std::fs::copy(source, into)?;
    let wal = sidecar(source, "-wal");
    if wal.exists() {
        std::fs::copy(&wal, sidecar(into, "-wal"))?;
    }
    if stamps(source)? != before {
        return Err(Error::failed(format!(
            "{} changed while it was being copied. Stop the web app or try again.",
            source.display()
        )));
    }
    Ok(())
}

fn stamps(source: &Path) -> Result<Vec<Option<(u64, SystemTime)>>> {
    SIDECARS
        .iter()
        .map(|suffix| match std::fs::metadata(sidecar(source, suffix)) {
            Ok(meta) => Ok(Some((meta.len(), meta.modified()?))),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        })
        .collect()
}

pub fn attach(conn: &Connection, snapshot: &Path, source: &Path) -> Result<()> {
    let not_beka = || {
        Error::failed(format!(
            "{} isn't a database from the Beka web app.",
            source.display()
        ))
    };
    let version: i64 = conn
        .execute(
            "ATTACH DATABASE ?1 AS old",
            [format!("{}?mode=ro", uri(snapshot))],
        )
        .and_then(|_| conn.query_row("PRAGMA old.user_version", [], |row| row.get(0)))
        .map_err(|_| not_beka())?;
    match version {
        VERSION => Ok(()),
        0 => Err(not_beka()),
        other => Err(Error::failed(format!(
            "{} is at schema version {other}, but beka convert reads only version {VERSION}, the web app's last. Open it with the latest web app once, then convert again.",
            source.display()
        ))),
    }
}

pub fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(suffix);
    PathBuf::from(name)
}

pub fn uri(path: &Path) -> String {
    let mut uri = String::from("file:");
    for byte in path.as_os_str().as_encoded_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                uri.push(char::from(*byte));
            }
            other => uri.push_str(&format!("%{other:02X}")),
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_paths_for_sqlite_uris() {
        assert_eq!(
            uri(Path::new("/tmp/My Data/beka?#%.db")),
            "file:/tmp/My%20Data/beka%3F%23%25.db"
        );
        assert_eq!(
            sidecar(Path::new("/tmp/beka.db"), "-wal"),
            Path::new("/tmp/beka.db-wal")
        );
    }
}
