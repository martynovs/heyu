//! Trait boundaries connecting `heyu-core` to AI brains and audio speakers.
//!
//! Concrete OS and network implementations live in `heyu-brain` and `heyu-audio`.

mod traits;

pub use traits::{BoxFuture, Brain, BrainError, Reply, Speaker, SpeakerError};
