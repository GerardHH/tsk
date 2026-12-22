//! Support for the `tsk list` command

use crate::vscode;
use std::error::Error;

/// List all tasks found in `path`
///
/// # Errors
/// Will return `Err` when `path` points to a file that doesn't contain valid JSONC.
pub fn list(path: &str) -> Result<(), Box<dyn Error>> {
    let task_file: vscode::TaskFile = vscode::load(path)?;
    for (index, task) in task_file.tasks.into_iter().enumerate() {
        if let Some(label) = task.label {
            println!("{label}");
        } else {
            let user_friendly_index = index + 1;
            eprintln!("warning: {path}: task {user_friendly_index}: No label, skipped");
        }
    }
    Ok(())
}
