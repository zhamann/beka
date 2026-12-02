use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::error::Result;

pub const KEEP: usize = 14;

pub fn daily(
    conn: &Connection,
    db_path: &Path,
    today: &str,
    keep: usize,
) -> Result<Option<PathBuf>> {
    let Some(dir) = folder(db_path) else {
        return Ok(None);
    };
    let prefix = prefix(db_path);
    let copy = dir.join(format!("{prefix}{today}.db"));
    if copy.exists() {
        return Ok(None);
    }
    std::fs::create_dir_all(&dir)?;
    conn.execute("VACUUM INTO ?1", [copy.to_string_lossy()])?;
    prune(&dir, &prefix, keep)?;
    Ok(Some(copy))
}

fn folder(db_path: &Path) -> Option<PathBuf> {
    if db_path.as_os_str() == ":memory:" {
        return None;
    }
    let parent = db_path.parent().unwrap_or(Path::new(""));
    Some(parent.join("backups"))
}

fn prefix(db_path: &Path) -> String {
    let stem = db_path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| "beka".to_string());
    format!("{stem}-")
}

fn prune(dir: &Path, prefix: &str, keep: usize) -> Result<()> {
    let mut copies: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| is_copy(path, prefix))
        .collect();
    copies.sort();
    let excess = copies.len().saturating_sub(keep);
    for old in &copies[..excess] {
        std::fs::remove_file(old)?;
    }
    Ok(())
}

fn is_copy(path: &Path, prefix: &str) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    name.strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(".db"))
        .is_some_and(|date| {
            date.len() == 10 && date.chars().all(|c| c.is_ascii_digit() || c == '-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn copies_once_a_day_and_prunes_old_copies() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("beka.db");
        let conn = db::create(&path).unwrap();
        conn.execute_batch("INSERT INTO members (name) VALUES ('Sam');")
            .unwrap();

        let first = daily(&conn, &path, "2026-12-01", 2).unwrap().unwrap();
        assert_eq!(first, dir.path().join("backups/beka-2026-12-01.db"));
        assert_eq!(daily(&conn, &path, "2026-12-01", 2).unwrap(), None);
        let copied: i64 = Connection::open(&first)
            .unwrap()
            .query_row("SELECT count(*) FROM members", [], |row| row.get(0))
            .unwrap();
        assert_eq!(copied, 1);

        std::fs::write(dir.path().join("backups/notes.txt"), "keep me").unwrap();
        daily(&conn, &path, "2026-12-02", 2).unwrap();
        daily(&conn, &path, "2026-12-03", 2).unwrap();
        let mut left: Vec<String> = std::fs::read_dir(dir.path().join("backups"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(
            left,
            ["beka-2026-12-02.db", "beka-2026-12-03.db", "notes.txt"]
        );
    }

    #[test]
    fn skips_in_memory_databases() {
        let conn = db::open_in_memory().unwrap();
        assert_eq!(
            daily(&conn, Path::new(":memory:"), "2026-12-01", KEEP).unwrap(),
            None
        );
    }
}
