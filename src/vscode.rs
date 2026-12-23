//! Load and parse `VSCode`s tasks.json

use jsonc_parser::{ParseOptions, parse_to_serde_value};
use serde::Deserialize;
use std::error::Error;

/// The root tasks.json document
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

/// A singular task
#[derive(Debug, Deserialize, PartialEq)]
pub struct Task {
    /// The name of the task
    pub label: Option<String>,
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
    use super::*;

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
            vec![
                Task {
                    label: Some("first".to_string())
                },
                Task {
                    label: Some("second".to_string())
                }
            ]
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
            vec![
                Task {
                    label: Some("first".to_string())
                },
                Task { label: None },
                Task {
                    label: Some("third".to_string())
                },
                Task { label: None },
            ]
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

        assert_eq!(
            task_file.tasks,
            vec![Task {
                label: Some("task".to_string())
            }]
        );
    }

    #[test]
    fn task_file_tasks_must_be_a_list() {
        let task_file = r#"{
            "tasks": {
                "label": "only task",
            }
        }"#
        .parse::<TaskFile>();

        assert!(task_file.is_err());
    }

    #[test]
    fn task_file_tasks_must_be_a_list_of_objects() {
        let task_file = r#"{
            "tasks": [
                1, 2, 3,
            ]
        }"#
        .parse::<TaskFile>();

        assert!(task_file.is_err());
    }

    #[test]
    fn task_file_with_no_content_fails() {
        let task_file = "".parse::<TaskFile>();

        assert!(task_file.is_err());
    }

    #[test]
    fn task_file_with_broken_json_fails() {
        let task_file = r#"{
                "tasks": [],
        "#
        .parse::<TaskFile>();

        assert!(task_file.is_err());
    }
}
