//! CLI tool to interact with `VSCode`s tasks.json

use clap::{Args, Parser, Subcommand};
use std::error::Error;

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
    /// Run specified task
    Run(RunArgs),
}

#[derive(Args)]
struct CommonArgs {
    /// Path to tasks.json from CWD
    #[arg(short, long, default_value_t = ".vscode/tasks.json".to_string())]
    path: String,
}

#[derive(Args)]
struct RunArgs {
    #[command(flatten)]
    common_args: CommonArgs,

    /// Task to run
    label: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Command::List(args)) => tsk::commands::list(&args.path)?,
        Some(Command::Run(args)) => tsk::commands::run(&args.common_args.path, &args.label)?,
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
