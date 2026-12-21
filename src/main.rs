use clap::{Parser, Subcommand};
use std::error::Error;

/// Interact with VSCode's tasks.json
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
    let result: String = std::fs::read_to_string(path)?;
    println!("{}", result);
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
