//! Subprocess adapter invoking `agy -p` to answer assistant prompts.
//!
//! Supports optional model overrides and returns trimmed stdout or stderr diagnostics.

use heyu_core::ports::{BoxFuture, Brain, BrainError, Reply};
use tokio::process::Command;

/// [`Brain`] implementation backed by the local `agy` CLI.
#[derive(Debug, Clone)]
pub struct AgyBrain {
    bin: String,
    model: Option<String>,
}

impl AgyBrain {
    /// Creates an `agy` brain invoking `bin` with an optional `--model` flag.
    pub fn new(bin: impl Into<String>, model: Option<String>) -> Self {
        Self {
            bin: bin.into(),
            model,
        }
    }

    fn build_args(&self, prompt: &str) -> Vec<String> {
        let mut args = vec![
            "-p".to_owned(),
            "--output-format".to_owned(),
            "text".to_owned(),
            "--disable-slash-commands".to_owned(),
        ];
        if let Some(model) = &self.model {
            args.push("--model".to_owned());
            args.push(model.clone());
        }
        args.push(prompt.to_owned());
        args
    }
}

impl Brain for AgyBrain {
    fn name(&self) -> &'static str {
        "agy"
    }

    fn ask<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, Result<Reply, BrainError>> {
        let trimmed = prompt.trim().to_owned();
        let bin = self.bin.clone();
        let args = self.build_args(&trimmed);
        Box::pin(async move {
            if trimmed.is_empty() {
                return Err(BrainError::EmptyPrompt);
            }
            let output = Command::new(&bin)
                .args(&args)
                .output()
                .await
                .map_err(|err| BrainError::Backend(format!("failed to spawn `{bin}`: {err}")))?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
                return Err(BrainError::Backend(format!(
                    "`{bin}` exited with {}: {stderr}",
                    output.status
                )));
            }

            let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            Ok(Reply {
                text,
                backend: "agy".to_owned(),
            })
        })
    }
}
