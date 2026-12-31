use std::process::Command;

use serde_json::Value;

#[test]
fn prints_json_on_stdout_and_failures_on_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let beka = |command: &str| -> (Option<i32>, String, String) {
        let output = Command::new(env!("CARGO_BIN_EXE_beka"))
            .env_clear()
            .env("BEKA_DB", dir.path().join("beka.db"))
            .args(command.split(' '))
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    };
    let (code, created, errors) = beka("init");
    assert_eq!((code, errors.as_str()), (Some(0), ""));
    assert_eq!(created.lines().count(), 1);
    let created: Value = serde_json::from_str(&created).unwrap();
    assert_eq!(created["created"], true);

    beka("members add --name Sam");
    let taken = "Another member already has that name.\n".to_string();
    assert_eq!(
        beka("members add --name SAM"),
        (Some(1), String::new(), taken)
    );
    assert_eq!(beka("membrs lst").0, Some(2));
}
