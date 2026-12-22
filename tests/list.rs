//! Tests for `tsk list`

use std::path::PathBuf;

use assert_cmd::Command;
use predicates::{boolean::PredicateBooleanExt, str::is_empty};

fn tsk_list_command() -> Command {
    let mut command = Command::cargo_bin("tsk").unwrap();
    command.arg("list");
    command
}

fn fixtures_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn tasks_file(fixture_name: &str) -> PathBuf {
    fixtures_path().join(fixture_name)
}

#[test]
fn labels_are_reported_on_stdout() {
    let mut command = tsk_list_command();
    command.current_dir(fixtures_path().join("workspace"));
    command
        .assert()
        .success()
        .stdout("echo (shell)\necho (process)\necho in a subfolder\n")
        .stderr(is_empty());
}

#[test]
fn missing_labels_are_reported_on_stderr() {
    let mut command = tsk_list_command();
    command.arg("--path").arg(tasks_file("missing-label.jsonc"));
    command
        .assert()
        .success()
        .stdout("first\nthird\n")
        .stderr(format!(
            "warning: {}: task 2: No label, skipped\n",
            tasks_file("missing-label.jsonc").display()
        ));
}

#[test]
fn empty_tasks_do_not_fail() {
    let mut command = tsk_list_command();
    command.arg("--path").arg(tasks_file("empty.jsonc"));
    command
        .assert()
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
}

// TODO:
// stderr isn't empty (`is_empty().not()`), and that it names the file once
// the message does.
#[test]
fn broken_tasks_json_fails() {
    let mut command = tsk_list_command();
    command.arg("--path").arg(tasks_file("truncated.jsonc"));
    command
        .assert()
        .code(1)
        .stdout(is_empty())
        .stderr(is_empty().not());
}

#[test]
fn path_to_a_non_existing_file_fails() {
    let mut command = tsk_list_command();
    command.arg("--path").arg("does_not_exist.jsonc");
    command
        .assert()
        .code(1)
        .stdout(is_empty())
        .stderr(is_empty().not());
}

#[test]
fn path_to_a_dir_fails() {
    let mut command = tsk_list_command();
    command.arg("--path").arg(fixtures_path().join("workspace"));
    command
        .assert()
        .code(1)
        .stdout(is_empty())
        .stderr(is_empty().not());
}

#[test]
fn tasks_json_without_tasks_do_not_fail() {
    let mut command = tsk_list_command();
    command.arg("--path").arg(tasks_file("missing_tasks.jsonc"));
    command
        .assert()
        .success()
        .stdout(is_empty())
        .stderr(is_empty());
}
