//! Support for the `tsk run` command

use std::{
    error::Error,
    process::{Command, ExitStatus},
};

use crate::{
    tsk::Tsk,
    vscode::{Task, TaskFile, load},
};

/// Run a task with `label` in task file found at `path`.
///
/// When the task file contains duplicate labels, the first one is matched and run.
///
/// # Errors
/// - Errors from `vscode::load`.
/// - Errors from `Tsk::TryFrom<Task>` as `vscode::ConversionError`.
/// - Errors from `Command::status` as `io::Error`.
/// - When task with `label` cannot be found in tasks file found at `path`.
/// - When task with `label` was terminated by signal.
///
/// # Returns
/// The `ExitStatus` of the task with `label` from `path`.
pub fn run(path: &str, label: &str) -> Result<ExitStatus, Box<dyn Error>> {
    let task_file = load(path)?;
    let task: Tsk = find_task(&task_file, label)
        .ok_or_else(|| format!("error: could not find '{label}' in '{path}'"))?
        .clone()
        .try_into()?;
    Ok(Command::from(&task).status()?)
}

fn find_task<'a>(task_file: &'a TaskFile, label: &str) -> Option<&'a Task> {
    task_file
        .tasks
        .iter()
        .find(|task| task.label.as_deref() == Some(label))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_when_tasks_are_empty_returns_none() {
        let task_file = TaskFile { tasks: vec![] };

        let result = find_task(&task_file, "some task");

        assert_eq!(result, None);
    }

    #[test]
    fn find_that_does_not_match_returns_none() {
        let task_file = TaskFile {
            tasks: vec![
                Task {
                    label: Some("first task".to_string()),
                    ..Default::default()
                },
                Task {
                    label: Some("second task".to_string()),
                    ..Default::default()
                },
            ],
        };

        let result = find_task(&task_file, "third task");

        assert_eq!(result, None);
    }

    #[test]
    fn find_middle_task_returns_the_middle_task() {
        let task_file = TaskFile {
            tasks: vec![
                Task {
                    label: Some("first task".to_string()),
                    ..Default::default()
                },
                Task {
                    label: Some("second task".to_string()),
                    ..Default::default()
                },
                Task {
                    label: Some("third task".to_string()),
                    ..Default::default()
                },
            ],
        };

        let result = find_task(&task_file, "second task");

        assert_eq!(result, Some(&task_file.tasks[1]));
    }

    #[test]
    fn find_only_returns_exact_match() {
        let task_file = TaskFile {
            tasks: vec![
                Task {
                    label: Some("first task".to_string()),
                    ..Default::default()
                },
                Task {
                    label: Some("second task".to_string()),
                    ..Default::default()
                },
                Task {
                    label: Some("third task".to_string()),
                    ..Default::default()
                },
            ],
        };

        let result = find_task(&task_file, "second");

        assert_eq!(result, None);
    }

    /// TODO: Perhaps we should fail and complain instead?
    #[test]
    fn find_duplicate_labels_returns_the_first() {
        let task_file = TaskFile {
            tasks: vec![
                Task {
                    label: Some("duplicate task".to_string()),
                    ..Default::default()
                },
                Task {
                    label: Some("duplicate task".to_string()),
                    ..Default::default()
                },
            ],
        };

        let result = find_task(&task_file, "duplicate task");

        assert_eq!(result, Some(&task_file.tasks[0]));
    }

    #[test]
    fn find_with_missing_labels_still_returns_the_match() {
        let task_file = TaskFile {
            tasks: vec![
                Task {
                    label: Some("first task".to_string()),
                    ..Default::default()
                },
                Task {
                    label: None,
                    ..Default::default()
                },
                Task {
                    label: Some("third task".to_string()),
                    command: None,
                    args: [].to_vec(),
                },
            ],
        };

        let result = find_task(&task_file, "third task");

        assert_eq!(result, Some(&task_file.tasks[2]));
    }
}
