use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";

struct Repo {
    dir: tempfile::TempDir,
}

impl Repo {
    fn new() -> Self {
        let repo = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        let init = repo.run(Path::new("git"), &["init", "--quiet"]);
        assert!(init.status.success(), "{init:?}");
        repo.stage("README.md", b"# A household\n");
        repo
    }

    fn run(&self, program: &Path, args: &[&str]) -> Output {
        Command::new(program)
            .args(args)
            .current_dir(self.dir.path())
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.dir.path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap()
    }

    fn write(&self, path: &str, content: &[u8]) {
        let full = self.dir.path().join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, content).unwrap();
    }

    fn stage(&self, path: &str, content: &[u8]) {
        self.write(path, content);
        let added = self.run(Path::new("git"), &["add", "--force", path]);
        assert!(added.status.success(), "{added:?}");
    }

    fn check(&self) -> (i32, String) {
        let script: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check-no-data");
        let output = self.run(&script, &[]);
        (
            output.status.code().unwrap(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    }
}

#[test]
fn passes_a_repository_of_ordinary_files() {
    let repo = Repo::new();
    repo.stage("docs/notes.md", b"It reads the SQLite format 3 header.\n");
    repo.stage("src/backups/restore.rs", b"fn main() {}\n");

    assert_eq!(repo.check(), (0, String::new()));
}

#[test]
fn rejects_data_databases_and_backups_by_path() {
    let cases = [
        ("beka.db", "is named like a SQLite database"),
        ("nested/beka.db-wal", "is named like a SQLite database"),
        ("beka.db-shm", "is named like a SQLite database"),
        ("export.sqlite", "is named like a SQLite database"),
        ("export.sqlite3", "is named like a SQLite database"),
        ("beka.db.gz", "is named like a SQLite database"),
        ("data/seed.json", "sits under data/ or local/"),
        ("local/transactions.csv", "sits under data/ or local/"),
        ("sample/local/seed.json", "sits under data/ or local/"),
        ("backups/latest", "is a backup"),
        ("seed.json.bak", "is a backup"),
        ("beka-2026-11-06-manual-123456789", "is a backup"),
    ];
    for (path, reason) in cases {
        let repo = Repo::new();
        repo.stage(path, b"{}\n");

        let (code, stderr) = repo.check();

        assert_eq!(code, 1, "{path}");
        assert!(stderr.contains(&format!("{path} {reason}")), "{stderr}");
    }
}

#[test]
fn rejects_a_sqlite_database_whatever_its_named() {
    let repo = Repo::new();
    repo.stage(
        "fixtures/notes.txt",
        &[SQLITE_HEADER, b"\x10\x00\x01\x01"].concat(),
    );

    let (code, stderr) = repo.check();

    assert_eq!(code, 1);
    assert!(
        stderr.contains("fixtures/notes.txt is a SQLite database"),
        "{stderr}"
    );
}

#[test]
fn checks_whats_staged_rather_than_the_working_copy() {
    let repo = Repo::new();
    repo.stage("fixtures/notes.txt", SQLITE_HEADER);
    repo.write("fixtures/notes.txt", b"plain text\n");

    assert_eq!(repo.check().0, 1);
}
