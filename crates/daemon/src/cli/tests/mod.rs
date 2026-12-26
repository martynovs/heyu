//! Unit tests for `heyu_daemon::cli`.

use clap::Parser;

use super::{execute, execute_with_shutdown, Cli, DaemonError};

#[tokio::test]
async fn run_starts_and_stops_on_shutdown() {
    let cli = Cli::parse_from(["heyu", "run", "--listen", "127.0.0.1:0"]);
    let out = execute_with_shutdown(cli, async {}).await.unwrap();
    assert!(out.starts_with("stopped (127.0.0.1:"));
}

#[tokio::test]
async fn status_and_ask_work_with_flags() {
    let status_cli = Cli::parse_from(["heyu", "--mute", "status"]);
    let status = execute(status_cli).await.unwrap();
    assert!(status.contains("\"backend\": \"agy\""));
    assert!(status.contains("\"speak_replies\": false"));

    let ask_cli = Cli::parse_from(["heyu", "--mute", "--agy-bin", "/bin/echo", "ask", "ping"]);
    let reply = execute(ask_cli).await.unwrap();
    assert!(reply.ends_with("ping"));
}

#[tokio::test]
async fn config_file_loading_and_validation_errors() {
    let dir = std::env::temp_dir().join(format!("heyu-cfg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cfg_path = dir.join("heyu.toml");
    std::fs::write(&cfg_path, "speak_replies = false\nvoice = \"Samantha\"\n").unwrap();

    let cli = Cli::parse_from(["heyu", "--config", cfg_path.to_str().unwrap(), "status"]);
    let out = execute(cli).await.unwrap();
    assert!(out.contains("\"speak_replies\": false"));

    let missing = Cli::parse_from(["heyu", "--config", "/nonexistent-heyu-cfg.toml", "status"]);
    assert!(matches!(execute(missing).await, Err(DaemonError::Io(_))));

    let bad = Cli::parse_from(["heyu", "--agy-bin", "", "status"]);
    assert!(matches!(execute(bad).await, Err(DaemonError::Config(_))));

    std::fs::remove_dir_all(&dir).unwrap();
}
