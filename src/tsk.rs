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
        if self.args.is_empty() {
            return self.program.clone();
        }
        std::iter::once(&self.program)
            .chain(self.args.iter())
            .map(|element| Self::add_quotes(element))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn add_quotes(input: &str) -> Cow<'_, str> {
        if Tsk::should_add_quotes(input) {
            return Cow::from(format!("'{input}'"));
        }
        Cow::from(input)
    }

    // The rules are in docs/tasks-json.md, "How a shell task's command line is built".
    fn should_add_quotes(input: &str) -> bool {
        if (input.starts_with('\'') && input.ends_with('\''))
            || (input.starts_with('"') && input.ends_with('"'))
        {
            return false;
        }
        let mut opening_quote: Option<char> = None;
        for current_char in input.chars() {
            match (opening_quote, current_char) {
                (Some('\''), '\'') | (Some('"'), '"') => opening_quote = None,
                (None, c @ ('\'' | '"')) => opening_quote = Some(c),
                (None, ' ') => return true,
                _ => {}
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn tsk_add_quotes() {
        let test_cases = [
            ("no_spaces", "no_spaces"),
            ("'quoted space'", "'quoted space'"),
            ("--arg='quoted arg'", "--arg='quoted arg'"),
            ("--arg=\"double quotes\"", "--arg=\"double quotes\""),
            ("--arg 'quoted arg'", "'--arg 'quoted arg''"),
            ("'quoted' 'words'", "'quoted' 'words'"),
            ("'quoted' \"words\"", "''quoted' \"words\"'"),
            ("quote's outside", "quote's outside"),
            ("\"quote's\" inside", "'\"quote's\" inside'"),
            ("echo \"hallo world\"", "'echo \"hallo world\"'"),
            ("$HOME", "$HOME"),
        ];

        for (input, expected_output) in test_cases {
            let result = Tsk::add_quotes(input);
            assert_eq!(result, expected_output, "{input}");
        }
    }

    // TODO: In tests/run.rs, remove `#[ignore]` from the two shell tests; they pass. Also add a test
    // that runs a shell task with `printf` and one argument with a space, to check that `sh` really
    // receives one argument. Comparing strings, as below, doesn't prove the command line works.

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
            (
                Tsk {
                    kind: TaskKind::Shell,
                    program: "three part program".to_string(),
                    args: vec!["with".to_string(), "args".to_string()],
                    ..Default::default()
                },
                "sh",
                vec!["-c", "'three part program' with args"],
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
