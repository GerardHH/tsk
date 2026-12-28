//! CLI tool to interact with `VSCode`s tasks.json

use clap::{Args, Parser, Subcommand};
use std::{
    error::Error,
    os::unix::process::ExitStatusExt,
    process::{ExitCode, ExitStatus},
};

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

fn to_exit_code(exit_status: ExitStatus) -> ExitCode {
    // On Unix, when a process is interrupted by signal, add 128 to the exit code
    const EXIT_CODE_ADD_TO_SIGNAL: i32 = 128;
    const EXIT_CODE_ON_FAIL: u8 = 1;
    let exit_code = exit_status
        .code()
        .or_else(|| {
            exit_status
                .signal()
                .map(|signal| signal + EXIT_CODE_ADD_TO_SIGNAL)
        })
        .and_then(|code| u8::try_from(code).ok())
        .unwrap_or_else(|| {
            eprintln!("warning: could not determine exit code from `{exit_status}`");
            eprintln!("warning: failing as `1` instead");
            EXIT_CODE_ON_FAIL
        });
    ExitCode::from(exit_code)
}

fn dispatch_command(cli: Cli) -> Result<ExitCode, Box<dyn Error>> {
    let exit_code: ExitCode = match cli.command {
        Some(Command::List(args)) => {
            tsk::commands::list(&args.path)?;
            ExitCode::SUCCESS
        }
        Some(Command::Run(args)) => {
            to_exit_code(tsk::commands::run(&args.common_args.path, &args.label)?)
        }
        None => {
            println!("No options");
            ExitCode::SUCCESS
        }
    };
    Ok(exit_code)
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    dispatch_command(cli).unwrap_or_else(|error| {
        eprintln!("error: {error}");
        ExitCode::FAILURE
    })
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
