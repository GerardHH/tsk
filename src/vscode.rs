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
    let raw_string: String = std::fs::read_to_string(path)?;
    let task_file: TaskFile = parse_to_serde_value(&raw_string, &ParseOptions::default())?;
    Ok(task_file)
}
