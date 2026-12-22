//! Support for the `tsk list` command

use crate::vscode;
use std::error::Error;

/// List all tasks found in `path`
///
/// # Panics
/// Does not panic because of `TaskFile.tasks` being `None`. Returns `Ok` instead without listing
/// anything.
///
/// # Errors
/// Will return `Err` when `path` points to a file that doesn't contain valid JSONC.
pub fn list(path: &str) -> Result<(), Box<dyn Error>> {
    let task_file: vscode::TaskFile = vscode::load(path)?;
    if task_file.tasks.is_none() {
        return Ok(());
    }
    for (index, task) in task_file.tasks.unwrap().into_iter().enumerate() {
        if let Some(label) = task.label {
            println!("{label}");
        } else {
            let user_friendly_index = index + 1;
            eprintln!("warning: {path}: task {user_friendly_index}: No label, skipped");
        }
    }
    Ok(())
}
