//! Tests for `tsk run`

mod common;

use common::{fixtures_path, tasks_file, tsk_command};
use predicates::str::{contains, is_empty, starts_with};

#[test]
fn running_a_process_task_prints_its_output() {
    let mut command = tsk_command("run");
    command.arg("echo (process)");
    command.current_dir(fixtures_path().join("workspace"));
    command
        .assert()
        .success()
        .stdout("hello from a process task\n")
        .stderr(is_empty());
}

#[test]
fn trying_a_process_task_that_doesnt_exist_fails() {
    let mut command = tsk_command("run");
    command.arg("no exist");
    command.current_dir(fixtures_path().join("workspace"));
    command
        .assert()
        .code(1)
        .stdout(is_empty())
        .stderr(starts_with("error:"))
        .stderr(contains(".vscode/tasks.json"))
        .stderr(contains("no exist"))
        .stderr(contains("could not find task"));
}

#[test]
fn trying_a_process_task_with_missing_command_fails() {
    let mut command = tsk_command("run");
    command.arg("no command (process)");
    command
        .arg("--path")
        .arg(tasks_file("missing-command.jsonc"));
    command
        .assert()
        .code(1)
        .stdout(is_empty())
        .stderr(starts_with("error:"))
        .stderr(contains("missing-command.jsonc"))
        .stderr(contains("no command (process)"))
        .stderr(contains("missing command"));
}

#[test]
fn trying_an_unsupported_task_type_fails() {
    let mut command = tsk_command("run");
    command.arg("build frontend");
    command
        .arg("--path")
        .arg(tasks_file("unsupported-type.jsonc"));
    command
        .assert()
        .code(1)
        .stdout(is_empty())
        .stderr(starts_with("error:"))
        .stderr(contains("unsupported-type.jsonc"))
        .stderr(contains("build frontend"))
        .stderr(contains("unsupported type"));
}

#[test]
fn failing_process_task_return_code_is_propagated() {
    let mut command = tsk_command("run");
    command.arg("fail (process)");
    command.arg("--path").arg(tasks_file("failing-tasks.jsonc"));
    command
        .assert()
        .code(42)
        .stdout(is_empty())
        .stderr(is_empty());
}

#[test]
fn process_stopped_by_signal_returns_the_signal() {
    const SIGNAL_CODE: u8 = 128;
    const TERM_CODE: u8 = 15;
    let mut command = tsk_command("run");
    command.arg("terminated (process)");
    command.arg("--path").arg(tasks_file("failing-tasks.jsonc"));
    command
        .assert()
        .code(i32::from(SIGNAL_CODE + TERM_CODE))
        .stdout(is_empty())
        .stderr(is_empty());
}

#[test]
#[ignore = "shell tasks are not supported yet"]
fn running_a_shell_task_prints_its_output() {
    let mut command = tsk_command("run");
    command.arg("echo (shell)");
    command.current_dir(fixtures_path().join("workspace"));
    command
        .assert()
        .success()
        .stdout("hello from a shell task\n")
        .stderr(is_empty());
}

#[test]
#[ignore = "shell tasks are not supported yet"]
fn failing_shell_task_return_code_is_propagated() {
    let mut command = tsk_command("run");
    command.arg("fail (shell)");
    command.arg("--path").arg(tasks_file("failing-tasks.jsonc"));
    command
        .assert()
        .code(42)
        .stdout(is_empty())
        .stderr(is_empty());
}
