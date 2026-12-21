use jsonc_parser::{ParseOptions, parse_to_serde_value};
use serde::Deserialize;
use std::error::Error;

#[derive(Deserialize)]
pub struct TaskFile {
    pub tasks: Vec<Task>,
}

#[derive(Deserialize)]
pub struct Task {
    pub label: Option<String>,
}

/// # Errors
/// Will return `Err` when `std::fs::read_to_string` or `parse_to_serde_value` fails.
pub fn load(path: &str) -> Result<TaskFile, Box<dyn Error>> {
    let raw_string: String = std::fs::read_to_string(path)?;
    let task_file: TaskFile = parse_to_serde_value(&raw_string, &ParseOptions::default())?;
    Ok(task_file)
}
