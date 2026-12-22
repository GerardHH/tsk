//! Collection of helpers to support the tests

use assert_cmd::Command;
use std::path::PathBuf;

pub(crate) fn tsk_command(sub_command: &str) -> Command {
    let mut command = Command::cargo_bin("tsk").unwrap();
    command.arg(sub_command);
    command
}

pub(crate) fn fixtures_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

pub(crate) fn tasks_file(fixture_name: &str) -> PathBuf {
    fixtures_path().join(fixture_name)
}
