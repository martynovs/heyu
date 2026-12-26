//! Assistant coordinator driving [`Brain`] and [`Speaker`] through lifecycle states.
//!
//! Stores bounded recent turn history and exposes snapshots for the web UI and tray.

use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ports::{Brain, BrainError, Reply, Speaker, SpeakerError};

use super::{AssistantState, Turn};

/// Maximum number of recent turns retained in memory.
const MAX_HISTORY: usize = 32;

/// Serializable daemon status returned to the web UI and menu bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusSnapshot {
    /// Current lifecycle state.
    pub state: AssistantState,
    /// Active brain backend name.
    pub backend: String,
    /// Whether spoken output is enabled.
    pub speak_replies: bool,
    /// Most recent conversation turns (oldest first).
    pub history: Vec<Turn>,
}

/// Errors returned while running an assistant turn.
#[derive(Debug, Error)]
pub enum AssistantError {
    /// The configured brain failed to produce a reply.
    #[error(transparent)]
    Brain(#[from] BrainError),
    /// Spoken output failed after a reply was generated.
    #[error(transparent)]
    Speaker(#[from] SpeakerError),
}

struct Inner {
    state: AssistantState,
    speak_replies: bool,
    history: Vec<Turn>,
}

/// Coordinates user turns across the configured [`Brain`] and [`Speaker`].
pub struct Assistant {
    brain: Arc<dyn Brain>,
    speaker: Arc<dyn Speaker>,
    inner: Mutex<Inner>,
}

impl Assistant {
    /// Creates a new assistant wired to the given brain and speaker.
    pub fn new(brain: Arc<dyn Brain>, speaker: Arc<dyn Speaker>, speak_replies: bool) -> Self {
        Self {
            brain,
            speaker,
            inner: Mutex::new(Inner {
                state: AssistantState::Idle,
                speak_replies,
                history: Vec::new(),
            }),
        }
    }

    /// Returns a snapshot of the current assistant state and history.
    pub fn snapshot(&self) -> StatusSnapshot {
        let guard = self.lock_inner();
        StatusSnapshot {
            state: guard.state,
            backend: self.brain.name().to_owned(),
            speak_replies: guard.speak_replies,
            history: guard.history.clone(),
        }
    }

    /// Enables or disables spoken output for future turns.
    pub fn set_speak_replies(&self, enabled: bool) {
        self.lock_inner().speak_replies = enabled;
    }

    /// Runs a prompt through the brain, records the turn, and optionally speaks it.
    pub async fn ask(&self, prompt: &str) -> Result<Reply, AssistantError> {
        let trimmed = prompt.trim();
        if trimmed.is_empty() {
            return Err(BrainError::EmptyPrompt.into());
        }

        self.set_state(AssistantState::Thinking);
        let reply = match self.brain.ask(trimmed).await {
            Ok(reply) => reply,
            Err(err) => {
                self.set_state(AssistantState::Idle);
                return Err(err.into());
            }
        };

        let should_speak = {
            let mut guard = self.lock_inner();
            if guard.history.len() >= MAX_HISTORY {
                guard.history.remove(0);
            }
            guard.history.push(Turn {
                prompt: trimmed.to_owned(),
                reply: reply.text.clone(),
                backend: reply.backend.clone(),
            });
            guard.speak_replies
        };

        if should_speak {
            self.set_state(AssistantState::Speaking);
            if let Err(err) = self.speaker.speak(&reply.text).await {
                self.set_state(AssistantState::Idle);
                return Err(err.into());
            }
        }

        self.set_state(AssistantState::Idle);
        Ok(reply)
    }

    fn set_state(&self, state: AssistantState) {
        self.lock_inner().state = state;
    }

    fn lock_inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
