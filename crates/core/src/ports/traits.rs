//! Core trait interfaces for AI brains and speech output.
//!
//! Uses boxed futures so backends remain object-safe across crate boundaries.

use std::{future::Future, pin::Pin};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Boxed `Send` future returned by async boundary traits.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Response returned by a [`Brain`] for a single user prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    /// Assistant reply text.
    pub text: String,
    /// Name of the backend that produced the reply.
    pub backend: String,
}

/// Errors returned by a [`Brain`] backend.
#[derive(Debug, Error)]
pub enum BrainError {
    /// Prompt was empty or whitespace-only.
    #[error("prompt must not be empty")]
    EmptyPrompt,
    /// Backend process or transport failed.
    #[error("brain backend failed: {0}")]
    Backend(String),
}

/// AI backend interface that turns a user prompt into a [`Reply`].
pub trait Brain: Send + Sync {
    /// Returns the human-readable backend name.
    fn name(&self) -> &'static str;

    /// Runs a single prompt turn and returns the assistant reply.
    fn ask<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, Result<Reply, BrainError>>;
}

/// Errors returned by a [`Speaker`] output backend.
#[derive(Debug, Error)]
pub enum SpeakerError {
    /// Audio playback or speech synthesis failed.
    #[error("speaker failed: {0}")]
    Output(String),
}

/// Audio output interface that speaks reply text aloud.
pub trait Speaker: Send + Sync {
    /// Speaks the given text aloud.
    fn speak<'a>(&'a self, text: &'a str) -> BoxFuture<'a, Result<(), SpeakerError>>;
}
