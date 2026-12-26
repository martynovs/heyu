//! Assistant lifecycle states and recorded conversation turns.
//!
//! Kept purely data-driven for clean serialization to the web UI and menu bar.

use serde::{Deserialize, Serialize};

/// Current lifecycle phase of the assistant daemon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AssistantState {
    /// Ready and waiting for a wake word, hotkey, or API request.
    #[default]
    Idle,
    /// Capturing speech from the microphone.
    Listening,
    /// Waiting for the configured AI brain to respond.
    Thinking,
    /// Playing back the spoken reply.
    Speaking,
}

/// One completed prompt/reply exchange stored in recent history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    /// User input prompt.
    pub prompt: String,
    /// Assistant reply text.
    pub reply: String,
    /// Backend that answered the turn.
    pub backend: String,
}
