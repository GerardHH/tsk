use clap::{Parser, Subcommand};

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

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Command::List) => {
            println!("list");
        }
        None => {
            println!("No options");
        }
    }
}
