//! Load and parse `VSCode`s tasks.json

use jsonc_parser::{ParseOptions, parse_to_serde_value};
use serde::Deserialize;
use std::{error::Error, fmt};

use crate::tsk::{TaskKind, Tsk};

/// The root `VSCode`s tasks.json document
#[derive(Debug, Deserialize)]
pub struct TaskFile {
    /// All the tasks
    #[serde(default)]
    pub tasks: Vec<Task>,
}

impl std::str::FromStr for TaskFile {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(parse_to_serde_value(s, &ParseOptions::default())?)
    }
}

/// A singular `VSCode` task
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Task {
    /// The name of the task
    /// Even though this field is optional, when missing this task cannot be selected or shown.
    pub label: Option<String>,
    /// Whether the task should run as a process or shell.
    /// Called `type` in `tasks.json`, but re-named to `kind` because of keyword reasons.
    /// When missing, process is selected.
    #[serde(rename = "type")]
    pub kind: Option<Type>,
    /// The command that will be executed.
    /// Even though field is optional, it is required when this task is selected to be run.
    pub command: Option<String>,
    /// The arguments that will be passed to `command`.
    #[serde(default)]
    pub args: Vec<String>,
}

/// Representation of `VSCcode`s task type.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    /// The task should be run as a shell
    Shell,
    /// The task should be run as a process
    Process,
    /// The task has an unsupported type
    #[serde(untagged)]
    Unsupported(String),
}

/// The types of errors that can occur when converting `Task` into `Tsk`.
#[derive(Debug)]
pub enum ConversionError {
    /// `Task` is missing the `label` field.
    MissingLabel,
    /// `Task` is missing the `command` field.
    MissingCommand,
    /// `Task` contains an unsupported type
    UnsupportedType {
        /// The string that was parsed instead
        kind: String,
    },
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConversionError::MissingLabel => write!(f, "missing label"),
            ConversionError::MissingCommand => write!(f, "missing command"),
            ConversionError::UnsupportedType { kind } => write!(f, "unsupported type `{kind}`"),
        }
    }
}

impl Error for ConversionError {}

impl TryFrom<Task> for Tsk {
    type Error = ConversionError;

    fn try_from(task: Task) -> Result<Self, Self::Error> {
        Ok(Tsk {
            name: task.label.ok_or(ConversionError::MissingLabel)?,
            kind: TaskKind::try_from(task.kind.unwrap_or(Type::Process))?,
            program: task.command.ok_or(ConversionError::MissingCommand)?,
            args: task.args,
        })
    }
}

impl TryFrom<Type> for TaskKind {
    type Error = ConversionError;

    fn try_from(kind: Type) -> Result<Self, Self::Error> {
        match kind {
            Type::Shell => Ok(TaskKind::Shell),
            Type::Process => Ok(TaskKind::Process),
            Type::Unsupported(kind) => Err(ConversionError::UnsupportedType { kind }),
        }
    }
}

/// Load `VSCode`s tasks.json into `TaskFile`.
///
/// # Errors
/// Will return `Err` when `path` points to a file that doesn't contain valid JSONC.
pub fn load(path: &str) -> Result<TaskFile, Box<dyn Error>> {
    std::fs::read_to_string(path)?.parse()
}

#[cfg(test)]
mod tests {
    use jsonc_parser::errors::{ParseError, ParseErrorKind};

    use super::*;

    use std::{assert_matches, borrow::ToOwned, fmt::Debug};

    #[track_caller]
    fn assert_shape_error<T>(result: Result<T, Box<dyn Error>>)
    where
        T: Debug,
    {
        assert!(matches!(
            result
                .unwrap_err()
                .downcast_ref::<ParseError>()
                .expect("error should be a jsonc_parser ParseError")
                .kind(),
            ParseErrorKind::Custom(_)
        ));
    }

    #[track_caller]
    fn assert_syntax_error<T>(result: Result<T, Box<dyn Error>>)
    where
        T: Debug,
    {
        assert_matches!(
            result
                .unwrap_err()
                .downcast_ref::<ParseError>()
                .expect("error should be a jsonc_parser ParseError")
                .kind(),
            ParseErrorKind::UnterminatedObject
        );
    }

    fn make_labeled_tasks(labels: &[Option<&str>]) -> Vec<Task> {
        labels
            .iter()
            .map(|label| Task {
                label: label.map(ToOwned::to_owned),
                ..Default::default()
            })
            .collect()
    }

    fn parse_task(task: &str) -> Result<Task, Box<dyn Error>> {
        Ok(format!(
            r#"{{
                "tasks": [
                    {task}
                ],
            }}"#
        )
        .parse::<TaskFile>()?
        .tasks
        .pop()
        .ok_or_else(|| {
            format!("After successful parse, task '{task}' still resulted in no Task")
        })?)
    }

    #[test]
    fn task_file_with_two_tasks() {
        let task_file: TaskFile = r#"{
            "tasks": [
                {
                    "label": "first",
                },
                {
                    "label": "second",
                },
            ],
        }"#
        .parse()
        .unwrap();

        assert_eq!(
            task_file.tasks,
            make_labeled_tasks(&[Some("first"), Some("second")])
        );
    }

    #[test]
    fn task_file_with_a_missing_labels_does_not_fail() {
        let task_file: TaskFile = r#"
        {
            "tasks": [
                {
                    "label": "first",
                },
                {},
                {
                    "label": "third",
                },
                {
                    "label": null,
                },
            ]
        }
        "#
        .parse()
        .unwrap();

        assert_eq!(
            task_file.tasks,
            make_labeled_tasks(&[Some("first"), None, Some("third"), None])
        );
    }

    #[test]
    fn task_file_with_empty_tasks_does_not_fail() {
        let task_file: TaskFile = r#"{
            "tasks": []
        }"#
        .parse()
        .unwrap();

        assert_eq!(task_file.tasks, []);
    }

    #[test]
    fn task_file_with_missing_tasks_does_not_fail() {
        let task_file: TaskFile = r"{}".parse().unwrap();

        assert_eq!(task_file.tasks, []);
    }

    #[test]
    fn task_file_with_unknown_fields_do_not_fail() {
        let task_file: TaskFile = r#"{
            "unknown_field": "unknown value",
            tasks: [
                {
                    "label": "task",
                }
            ],
        }"#
        .parse()
        .unwrap();

        assert_eq!(task_file.tasks, make_labeled_tasks(&[Some("task")]));
    }

    #[test]
    fn task_file_tasks_must_be_a_list() {
        let task_file = r#"{
            "tasks": {
                "label": "only task",
            }
        }"#
        .parse::<TaskFile>();

        assert_shape_error(task_file);
    }

    #[test]
    fn task_file_tasks_must_be_a_list_of_objects() {
        let task_file = r#"{
            "tasks": [
                1, 2, 3,
            ]
        }"#
        .parse::<TaskFile>();

        assert_shape_error(task_file);
    }

    #[test]
    fn task_file_with_no_content_fails() {
        let task_file = "".parse::<TaskFile>();

        assert_shape_error(task_file);
    }

    #[test]
    fn task_file_with_broken_json_fails() {
        let task_file = r#"{
                "tasks": [],
        "#
        .parse::<TaskFile>();

        assert_syntax_error(task_file);
    }

    #[test]
    fn task_with_command() {
        let task = parse_task(r#"{"command": "echo hello",}"#).unwrap();

        assert_eq!(
            task,
            Task {
                command: Some("echo hello".to_string()),
                ..Default::default()
            }
        );
    }

    #[test]
    fn task_with_command_missing() {
        let task = parse_task("{}").unwrap();

        assert_eq!(
            task,
            Task {
                command: None,
                ..Default::default()
            }
        );
    }

    #[test]
    fn task_with_args() {
        let task = parse_task(r#"{"args": [ "echo", "hello" ], }"#).unwrap();

        assert_eq!(
            task,
            Task {
                args: vec!["echo".to_string(), "hello".to_string()],
                ..Default::default()
            }
        );
    }

    #[test]
    fn task_with_args_missing() {
        let task = parse_task("{}").unwrap();

        assert_eq!(
            task,
            Task {
                args: vec![],
                ..Default::default()
            }
        );
    }

    #[test]
    fn task_with_wrong_args_type() {
        let task = parse_task(r#"{"args": { "echo", "hello", }, }"#);

        assert_shape_error(task);
    }

    #[test]
    fn task_into_tsk_with_label_command_args_converts() {
        let expected = Tsk {
            name: "print hallo".to_string(),
            kind: TaskKind::Process,
            program: "echo".to_string(),
            args: vec!["hallo".to_string(), "world".to_string()],
        };
        let converted = Tsk::try_from(Task {
            label: Some("print hallo".to_string()),
            kind: Some(Type::Process),
            command: Some("echo".to_string()),
            args: vec!["hallo".to_string(), "world".to_string()],
            ..Default::default()
        })
        .unwrap();

        assert_eq!(expected, converted);
    }

    #[test]
    fn task_into_tsk_with_label_command_converts() {
        let expected = Tsk {
            name: "print hallo".to_string(),
            program: "echo".to_string(),
            ..Default::default()
        };
        let converted = Tsk::try_from(Task {
            label: Some("print hallo".to_string()),
            command: Some("echo".to_string()),
            ..Default::default()
        })
        .unwrap();

        assert_eq!(expected, converted);
    }

    #[test]
    fn task_into_tsk_with_label_args_fails_conversion() {
        let converted = Tsk::try_from(Task {
            label: Some("print hallo".to_string()),
            args: vec!["hallo".to_string(), "world".to_string()],
            ..Default::default()
        });

        assert_matches!(converted, Err(ConversionError::MissingCommand));
    }

    #[test]
    fn task_into_tsk_with_label_fails_conversion() {
        let converted = Tsk::try_from(Task {
            label: Some("print hallo".to_string()),
            ..Default::default()
        });

        assert_matches!(converted, Err(ConversionError::MissingCommand));
    }

    #[test]
    fn task_into_tsk_with_command_fails_conversion() {
        let converted = Tsk::try_from(Task {
            command: Some("echo hallo".to_string()),
            ..Default::default()
        });

        assert_matches!(converted, Err(ConversionError::MissingLabel));
    }

    #[test]
    fn task_into_tsk_with_nothing_fails_conversion() {
        let converted = Tsk::try_from(Task::default());

        assert_matches!(converted, Err(ConversionError::MissingLabel));
    }

    #[test]
    fn parse_task_task_type() {
        let test_cases = [
            (r#"{ "type": "process" }"#, Some(Type::Process)),
            (r#"{ "type": "shell" }"#, Some(Type::Shell)),
            (
                r#"{ "type": "anything else" }"#,
                Some(Type::Unsupported("anything else".to_string())),
            ),
            (r#"{ "type": null }"#, None),
            ("{}", None),
        ];

        for (task_string, expected_kind) in test_cases {
            let expected = Task {
                kind: expected_kind.clone(),
                ..Default::default()
            };
            let task = parse_task(task_string).unwrap_or_else(|error| {
                panic!("could not parse task string `{task_string}`: {error}")
            });

            assert_eq!(task, expected, "input: `{task_string}`");
        }
    }
}
