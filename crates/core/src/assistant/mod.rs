//! Assistant lifecycle state machine and conversation turn history.
//!
//! Coordinates prompt execution, state transitions, and optional spoken output.

mod engine;
mod state;

pub use engine::{Assistant, AssistantError, StatusSnapshot};
pub use state::{AssistantState, Turn};

#[cfg(test)]
mod tests;
