//! Speech synthesis implementations of [`heyu_core::ports::Speaker`].
//!
//! Re-exports [`SaySpeaker`] for macOS speech output and [`SilentSpeaker`] for muted mode.

mod say;

pub use say::{SaySpeaker, SilentSpeaker};

#[cfg(test)]
mod tests;
