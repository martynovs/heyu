//! Unit tests for `heyu_audio::speech`.

use heyu_core::ports::{Speaker, SpeakerError};

use super::{SaySpeaker, SilentSpeaker};

#[tokio::test]
async fn say_speaker_invokes_binary_and_handles_empty_or_errors() {
    let mac = SaySpeaker::macos("Samantha");
    mac.speak("   ").await.unwrap();

    let ok = SaySpeaker::with_bin("/usr/bin/true", "Samantha");
    ok.speak("hello").await.unwrap();

    let failing = SaySpeaker::with_bin("/usr/bin/false", "Samantha");
    assert!(matches!(
        failing.speak("hello").await,
        Err(SpeakerError::Output(_))
    ));

    let missing = SaySpeaker::with_bin("/nonexistent-heyu-say", "Samantha");
    assert!(matches!(
        missing.speak("hello").await,
        Err(SpeakerError::Output(_))
    ));
}

#[tokio::test]
async fn silent_speaker_always_succeeds() {
    let speaker = SilentSpeaker;
    speaker.speak("anything").await.unwrap();
}
