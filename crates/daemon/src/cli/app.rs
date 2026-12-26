//! Argument definitions and execution logic for the `heyu` binary.
//!
//! Supports `run` (web UI + daemon), `ask` (one-shot prompt), and `config` (print effective config).

use std::{path::PathBuf, sync::Arc};

use clap::{Parser, Subcommand};
use heyu_audio::speech::{SaySpeaker, SilentSpeaker};
use heyu_brain::agy::AgyBrain;
use heyu_core::assistant::{Assistant, AssistantError};
use heyu_core::config::{Config, ConfigError};
use heyu_core::ports::Speaker;
use thiserror::Error;
use tokio::net::TcpListener;

/// Native macOS voice assistant daemon with menu bar and web UI.
#[derive(Debug, Parser)]
#[command(name = "heyu", version, about = "Native macOS voice assistant")]
pub struct Cli {
    /// Path to an optional TOML configuration file.
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,
    /// Override the `agy` executable path.
    #[arg(long, global = true)]
    pub agy_bin: Option<String>,
    /// Disable spoken audio replies.
    #[arg(long, global = true)]
    pub mute: bool,
    /// Subcommand to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Supported `heyu` CLI subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Start the local daemon and web UI server.
    Run {
        /// Override the HTTP listen address (e.g. `127.0.0.1:8787`).
        #[arg(long)]
        listen: Option<String>,
    },
    /// Send a single prompt to the configured brain and print the reply.
    Ask {
        /// Prompt text to send.
        prompt: String,
    },
    /// Print the resolved configuration as JSON.
    Status,
}

/// Errors returned by [`execute`].
#[derive(Debug, Error)]
pub enum DaemonError {
    /// Reading the config file or binding a socket failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// Parsing or validating configuration failed.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// Running an assistant turn failed.
    #[error(transparent)]
    Assistant(#[from] AssistantError),
    /// Serializing output JSON failed.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Executes a parsed [`Cli`] command using `Ctrl-C` as the shutdown trigger.
pub async fn execute(cli: Cli) -> Result<String, DaemonError> {
    execute_with_shutdown(cli, async {
        drop(tokio::signal::ctrl_c().await);
    })
    .await
}

/// Executes a parsed [`Cli`] command with a caller-supplied shutdown future.
pub async fn execute_with_shutdown<F>(cli: Cli, shutdown: F) -> Result<String, DaemonError>
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    let mut cfg = load_config(cli.config.as_deref())?;
    if let Some(bin) = cli.agy_bin {
        cfg.agy_bin = bin;
    }
    if cli.mute {
        cfg.speak_replies = false;
    }
    cfg.validate()?;

    let assistant = build_assistant(&cfg);
    match cli.command {
        Command::Status => Ok(serde_json::to_string_pretty(&assistant.snapshot())?),
        Command::Ask { prompt } => {
            let reply = assistant.ask(&prompt).await?;
            Ok(reply.text)
        }
        Command::Run { listen } => {
            let addr = listen.unwrap_or_else(|| cfg.listen.clone());
            let listener = TcpListener::bind(&addr).await?;
            let bound = listener.local_addr()?;
            tracing::info!(%bound, "heyu web UI listening");
            heyu_web::server::serve(listener, assistant, shutdown).await?;
            Ok(format!("stopped ({bound})"))
        }
    }
}

fn load_config(path: Option<&std::path::Path>) -> Result<Config, DaemonError> {
    match path {
        Some(p) => {
            let raw = std::fs::read_to_string(p)?;
            Ok(Config::from_toml(&raw)?)
        }
        None => Ok(Config::default()),
    }
}

fn build_assistant(cfg: &Config) -> Arc<Assistant> {
    let brain = Arc::new(AgyBrain::new(cfg.agy_bin.clone(), cfg.model.clone()));
    let speaker: Arc<dyn Speaker> = if cfg.speak_replies {
        Arc::new(SaySpeaker::macos(cfg.voice.clone()))
    } else {
        Arc::new(SilentSpeaker)
    };
    Arc::new(Assistant::new(brain, speaker, cfg.speak_replies))
}
