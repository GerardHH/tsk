//! CLI tool to interact with `VSCode`s tasks.json

use clap::{Parser, Subcommand};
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
    List,
}

fn list(path: &str) -> Result<(), Box<dyn Error>> {
    let task_file: vscode::TaskFile = vscode::load(path)?;
    for task in task_file.tasks {
        match task.label {
            Some(label) => {
                println!("{label}");
            }
            None => {
                eprintln!("No label, skipping");
            }
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Command::List) => list(".vscode/tasks.json")?,
        None => {
            println!("No options");
        }
    }
    Ok(())
}
