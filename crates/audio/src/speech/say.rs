//! macOS `say` speech synthesizer and silent fallback speaker.
//!
//! Invokes the configured speech command asynchronously without blocking the Tokio runtime.

use heyu_core::ports::{BoxFuture, Speaker, SpeakerError};
use tokio::process::Command;

/// [`Speaker`] backed by macOS `/usr/bin/say` (or an injected test binary).
#[derive(Debug, Clone)]
pub struct SaySpeaker {
    bin: String,
    voice: String,
}

impl SaySpeaker {
    /// Creates a speaker using the system `/usr/bin/say` binary and given voice.
    pub fn macos(voice: impl Into<String>) -> Self {
        Self::with_bin("/usr/bin/say", voice)
    }

    /// Creates a speaker using a custom executable path (useful for testing).
    pub fn with_bin(bin: impl Into<String>, voice: impl Into<String>) -> Self {
        Self {
            bin: bin.into(),
            voice: voice.into(),
        }
    }
}

impl Speaker for SaySpeaker {
    fn speak<'a>(&'a self, text: &'a str) -> BoxFuture<'a, Result<(), SpeakerError>> {
        let bin = self.bin.clone();
        let voice = self.voice.clone();
        let text = text.trim().to_owned();
        Box::pin(async move {
            if text.is_empty() {
                return Ok(());
            }
            let status = Command::new(&bin)
                .args(["-v", &voice, &text])
                .status()
                .await
                .map_err(|err| SpeakerError::Output(format!("failed to spawn `{bin}`: {err}")))?;

            if !status.success() {
                return Err(SpeakerError::Output(format!(
                    "`{bin}` exited with {status}"
                )));
            }
            Ok(())
        })
    }
}

/// No-op [`Speaker`] used when spoken output is disabled.
#[derive(Debug, Clone, Copy, Default)]
pub struct SilentSpeaker;

impl Speaker for SilentSpeaker {
    fn speak<'a>(&'a self, _text: &'a str) -> BoxFuture<'a, Result<(), SpeakerError>> {
        Box::pin(async { Ok(()) })
    }
}
