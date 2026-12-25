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

impl From<&Tsk> for Command {
    fn from(task: &Tsk) -> Self {
        let mut command = Command::new(&task.program);
        command.args(&task.args);
        command
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn tsk_into_command_with_name_program_args_converts() {
        let converted = Command::from(Tsk {
            name: "print hallo".to_string(),
            program: "echo".to_string(),
            args: vec!["hallo".to_string(), "world".to_string()],
        });

        assert_eq!(converted.get_program(), "echo");
        let args: Vec<&OsStr> = converted.get_args().collect();
        assert_eq!(args, &["hallo", "world"]);
    }

    #[test]
    fn tsk_into_command_without_args_converts_without_args() {
        let converted = Command::from(Tsk {
            program: "echo".to_string(),
            ..Default::default()
        });

        assert_eq!(converted.get_program(), "echo");
        let args: Vec<&OsStr> = converted.get_args().collect();
        assert_eq!(args, [] as [&OsStr; 0]);
    }
}
