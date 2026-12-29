//! The intermediate task type, aptly named `tsk`, that other task provider will need to transform into.

use std::{borrow::Cow, process::Command};

/// The task type used throughout `tsk`.
#[derive(Debug, Default, PartialEq)]
pub struct Tsk {
    /// The name of the task
    pub name: String,
    /// The kind of task
    pub kind: TaskKind,
    /// The program that will be executed
    pub program: String,
    /// The arguments of `program`
    pub args: Vec<String>,
}

/// How the task will be run
#[derive(Clone, Debug, Default, PartialEq)]
pub enum TaskKind {
    /// Start `Tsk` as a process
    #[default]
    Process,
    /// Start `Tsk` as a shell
    Shell,
}

impl Tsk {
    /// Create a `std::process::Command` based on the content of `Tsk`.
    #[must_use]
    pub fn command(&self) -> Command {
        match &self.kind {
            TaskKind::Process => {
                let mut command = Command::new(&self.program);
                command.args(&self.args);
                command
            }

            TaskKind::Shell => {
                let mut command = Command::new("sh");
                command.arg("-c");
                command.arg(self.make_command_line());
                command
            }
        }
    }

    /// Turns [`Tsk`] into a single command line string:
    /// - If [`Tsk::args`] is empty, then [`Tsk::program`] is returned as is.
    /// - If [`Tsk::args`] is not empty, then [`Tsk::program`] + [`Tsk::args`] is returned, where:
    ///    - Every element that contains spaces outside of quotes, gets quoted.
    ///    - Every element is joined with a space between each.
    ///
    /// Rules for handling quotes are copied from `VSCode`.
    fn make_command_line(&self) -> String {
        let program = self.program.clone();
        if self.args.is_empty() {
            return program;
        }
        std::iter::once(&program)
            .chain(self.args.iter())
            .map(|element| Self::add_quotes(element))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn add_quotes(input: &str) -> Cow<'_, str> {
        if !input.contains(' ') {
            return Cow::from(input);
        }
        Cow::from(format!("'{input}'"))
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn tsk_command() {
        let test_cases = [
            (
                Tsk {
                    kind: TaskKind::Process,
                    program: "echo".to_string(),
                    args: vec!["hallo".to_string(), "world".to_string()],
                    ..Default::default()
                },
                "echo",
                vec!["hallo", "world"],
            ),
            (
                Tsk {
                    kind: TaskKind::Process,
                    program: "echo hallo world".to_string(),
                    ..Default::default()
                },
                "echo hallo world",
                vec![],
            ),
            (
                Tsk {
                    kind: TaskKind::Shell,
                    program: "echo".to_string(),
                    args: vec!["hallo".to_string(), "world".to_string()],
                    ..Default::default()
                },
                "sh",
                vec!["-c", "echo hallo world"],
            ),
            (
                Tsk {
                    kind: TaskKind::Shell,
                    program: "echo hallo world".to_string(),
                    ..Default::default()
                },
                "sh",
                vec!["-c", "echo hallo world"],
            ),
            (
                Tsk {
                    kind: TaskKind::Shell,
                    program: "touch".to_string(),
                    args: vec!["file with spaces".to_string()],
                    ..Default::default()
                },
                "sh",
                vec!["-c", "touch 'file with spaces'"],
            ),
        ];
        for (input_task, expected_program, expected_args) in test_cases {
            let command = input_task.command();

            assert_eq!(command.get_program(), expected_program, "{input_task:?}");
            let args: Vec<&OsStr> = command.get_args().collect();
            assert_eq!(args, expected_args, "{input_task:?}");
        }
    }
}
