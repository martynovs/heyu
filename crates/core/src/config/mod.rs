//! Configuration types and TOML parsing for `heyu`.
//!
//! Re-exports the daemon configuration model and its validation errors.

mod settings;

pub use settings::{BrainKind, Config, ConfigError};

#[cfg(test)]
mod tests;
