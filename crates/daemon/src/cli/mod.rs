//! Command-line interface and daemon runner for `heyu`.
//!
//! Re-exports [`Cli`], [`Command`], [`DaemonError`], and [`execute`].

mod app;

pub use app::{execute, execute_with_shutdown, Cli, Command, DaemonError};

#[cfg(test)]
mod tests;
