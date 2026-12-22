//! CLI tool to interact with `VSCode`s tasks.json

use clap::{Args, Parser, Subcommand};
use std::error::Error;
use tsk::vscode;

/// Interact with `VSCode`'s tasks.json
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// List discovered tasks
    List(CommonArgs),
}

#[derive(Args)]
struct CommonArgs {
    /// Path to tasks.json from CWD
    #[arg(short, long, default_value_t = ".vscode/tasks.json".to_string())]
    path: String,
}

fn list(path: &str) -> Result<(), Box<dyn Error>> {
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

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Command::List(args)) => list(&args.path)?,
        None => {
            println!("No options");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli() {
        Cli::command().debug_assert();
    }
}
