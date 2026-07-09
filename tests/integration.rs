use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn reports_manual_for_regular_file() {
    let temp_dir = tempdir().unwrap();
    let file_path = temp_dir.path().join("sample.txt");
    fs::write(&file_path, "hello").unwrap();

    let mut cmd = Command::cargo_bin("how").unwrap();
    cmd.arg(&file_path);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Installation Method: Manual"))
        .stdout(predicate::str::contains("Managed: No"));
}

#[test]
fn rejects_missing_path() {
    let mut cmd = Command::cargo_bin("how").unwrap();
    cmd.arg("/definitely/does/not/exist");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("invalid path"));
}

#[test]
fn accepts_relative_path() {
    let mut cmd = Command::cargo_bin("how").unwrap();
    cmd.arg("Cargo.toml");

    cmd.assert().success();
}

#[test]
fn accepts_bare_command_name_from_path() {
    let temp_dir = tempdir().unwrap();
    let executable_path = temp_dir.path().join("example-tool");
    fs::write(&executable_path, "#!/bin/sh\nexit 0\n").unwrap();

    #[cfg(unix)]
    {
        let mut permissions = fs::metadata(&executable_path).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&executable_path, permissions).unwrap();
    }

    let mut path_entries = vec![temp_dir.path().to_path_buf()];
    if let Some(existing) = std::env::var_os("PATH") {
        path_entries.extend(std::env::split_paths(&existing));
    }
    let new_path = std::env::join_paths(path_entries).unwrap();

    let mut cmd = Command::cargo_bin("how").unwrap();
    cmd.arg("example-tool").env("PATH", new_path);

    cmd.assert().success();
}
