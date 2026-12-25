//! The intermediate task type, aptly named `tsk`, that other task provider will need to transform into.

use std::process::Command;

/// The task type used throughout `tsk`.
#[derive(Debug, Default, PartialEq)]
pub struct Tsk {
    /// The name of the task
    pub name: String,
    /// The program that will be executed
    pub program: String,
    /// The arguments of `program`
    pub args: Vec<String>,
}

impl Tsk {
    /// Create a `std::process::Command` based on the content of `Tsk`.
    #[must_use]
    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.args);
        command
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn tsk_into_command_with_name_program_args_converts() {
        let command = Tsk {
            name: "print hallo".to_string(),
            program: "echo".to_string(),
            args: vec!["hallo".to_string(), "world".to_string()],
        }
        .command();

        assert_eq!(command.get_program(), "echo");
        let args: Vec<&OsStr> = command.get_args().collect();
        assert_eq!(args, &["hallo", "world"]);
    }

    #[test]
    fn tsk_into_command_without_args_converts_without_args() {
        let command = Tsk {
            program: "echo".to_string(),
            ..Default::default()
        }
        .command();

        assert_eq!(command.get_program(), "echo");
        let args: Vec<&OsStr> = command.get_args().collect();
        assert_eq!(args, [] as [&OsStr; 0]);
    }
}
