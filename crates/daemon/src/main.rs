//! Entry point for the `heyu` macOS voice assistant binary.
//!
//! Initializes structured logging, parses CLI arguments, and runs the Tokio runtime.

use std::process::ExitCode;

use clap::Parser;
use heyu_daemon::cli::{execute, Cli};

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();
    match execute(cli).await {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
