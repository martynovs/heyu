//! TOML-backed configuration model for the `heyu` daemon.
//!
//! Provides sensible macOS defaults and rejects empty addresses or binaries.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Default local HTTP bind address for the web UI and API.
pub const DEFAULT_LISTEN: &str = "127.0.0.1:8787";

/// Default CLI binary used by the `agy` brain backend.
pub const DEFAULT_AGY_BIN: &str = "agy";

/// Default voice name passed to macOS speech synthesis when unset.
pub const DEFAULT_VOICE: &str = "Samantha";

/// Supported AI brain backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum BrainKind {
    /// Local `agy` CLI backed by the user's Antigravity subscription.
    #[default]
    Agy,
}

/// Top-level `heyu` daemon configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Local socket address for the HTTP API and web UI.
    pub listen: String,
    /// Selected AI brain backend.
    pub brain: BrainKind,
    /// Path or name of the `agy` executable.
    pub agy_bin: String,
    /// Optional model override passed to `agy --model`.
    pub model: Option<String>,
    /// Whether spoken output is enabled for replies.
    pub speak_replies: bool,
    /// macOS voice name used by the speech synthesizer.
    pub voice: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            listen: DEFAULT_LISTEN.to_owned(),
            brain: BrainKind::default(),
            agy_bin: DEFAULT_AGY_BIN.to_owned(),
            model: None,
            speak_replies: true,
            voice: DEFAULT_VOICE.to_owned(),
        }
    }
}

/// Errors produced when parsing or validating [`Config`].
#[derive(Debug, Error)]
pub enum ConfigError {
    /// Failed to parse TOML syntax or types.
    #[error("invalid config TOML: {0}")]
    Parse(#[from] toml::de::Error),
    /// A required string field was blank.
    #[error("config field `{0}` must not be empty")]
    EmptyField(&'static str),
}

impl Config {
    /// Parses a TOML string and validates all required fields.
    pub fn from_toml(raw: &str) -> Result<Self, ConfigError> {
        let cfg: Self = toml::from_str(raw)?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Ensures required configuration fields are non-empty.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.listen.trim().is_empty() {
            return Err(ConfigError::EmptyField("listen"));
        }
        if self.agy_bin.trim().is_empty() {
            return Err(ConfigError::EmptyField("agy_bin"));
        }
        if self.voice.trim().is_empty() {
            return Err(ConfigError::EmptyField("voice"));
        }
        Ok(())
    }
}
