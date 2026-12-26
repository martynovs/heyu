//! Unit tests for `heyu_brain::agy`.

use heyu_core::ports::{Brain, BrainError};

use super::AgyBrain;

#[tokio::test]
async fn ask_executes_command_and_returns_stdout() {
    let brain = AgyBrain::new("/bin/echo", Some("Gemini Helium".to_owned()));
    assert_eq!(brain.name(), "agy");
    let reply = brain.ask("hello world").await.unwrap();
    assert_eq!(reply.backend, "agy");
    assert!(reply.text.contains("--model Gemini Helium"));
    assert!(reply.text.ends_with("hello world"));
}

#[tokio::test]
async fn ask_rejects_empty_prompt_and_reports_process_errors() {
    let brain = AgyBrain::new("/bin/echo", None);
    assert!(matches!(
        brain.ask("   ").await,
        Err(BrainError::EmptyPrompt)
    ));

    let missing = AgyBrain::new("/nonexistent-heyu-agy-bin", None);
    assert!(matches!(
        missing.ask("hi").await,
        Err(BrainError::Backend(_))
    ));

    let failing = AgyBrain::new("/usr/bin/false", None);
    assert!(matches!(
        failing.ask("hi").await,
        Err(BrainError::Backend(_))
    ));
}
