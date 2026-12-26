//! Unit tests for `heyu_core::assistant`.

use std::sync::{Arc, Mutex};

use crate::ports::{BoxFuture, Brain, BrainError, Reply, Speaker, SpeakerError};

use super::{Assistant, AssistantError, AssistantState};

struct StubBrain {
    result: Result<String, String>,
}

impl Brain for StubBrain {
    fn name(&self) -> &'static str {
        "stub"
    }

    fn ask<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, Result<Reply, BrainError>> {
        let res = self.result.clone();
        let prompt = prompt.to_owned();
        Box::pin(async move {
            match res {
                Ok(prefix) => Ok(Reply {
                    text: format!("{prefix}: {prompt}"),
                    backend: "stub".to_owned(),
                }),
                Err(msg) => Err(BrainError::Backend(msg)),
            }
        })
    }
}

struct StubSpeaker {
    spoken: Mutex<Vec<String>>,
    fail: bool,
}

impl Speaker for StubSpeaker {
    fn speak<'a>(&'a self, text: &'a str) -> BoxFuture<'a, Result<(), SpeakerError>> {
        let text = text.to_owned();
        let fail = self.fail;
        Box::pin(async move {
            if fail {
                return Err(SpeakerError::Output("audio busy".to_owned()));
            }
            self.spoken.lock().unwrap().push(text);
            Ok(())
        })
    }
}

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Waker};
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut fut = Box::pin(fut);
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("stub future unexpectedly pending"),
    }
}

#[test]
fn ask_records_turn_and_speaks_when_enabled() {
    let brain = Arc::new(StubBrain {
        result: Ok("hi".to_owned()),
    });
    let speaker = Arc::new(StubSpeaker {
        spoken: Mutex::new(Vec::new()),
        fail: false,
    });
    let assistant = Assistant::new(brain, speaker.clone(), true);

    let reply = block_on(assistant.ask("  hello  ")).unwrap();
    assert_eq!(reply.text, "hi: hello");
    assert_eq!(speaker.spoken.lock().unwrap().as_slice(), ["hi: hello"]);

    let snap = assistant.snapshot();
    assert_eq!(snap.state, AssistantState::Idle);
    assert_eq!(snap.backend, "stub");
    assert_eq!(snap.history.len(), 1);
    assert_eq!(snap.history[0].prompt, "hello");
}

#[test]
fn ask_skips_speaker_when_disabled_and_caps_history() {
    let brain = Arc::new(StubBrain {
        result: Ok("ok".to_owned()),
    });
    let speaker = Arc::new(StubSpeaker {
        spoken: Mutex::new(Vec::new()),
        fail: false,
    });
    let assistant = Assistant::new(brain, speaker.clone(), true);
    assistant.set_speak_replies(false);

    for idx in 0..35 {
        block_on(assistant.ask(&format!("turn {idx}"))).unwrap();
    }

    assert!(speaker.spoken.lock().unwrap().is_empty());
    let snap = assistant.snapshot();
    assert_eq!(snap.history.len(), 32);
    assert_eq!(snap.history[0].prompt, "turn 3");
}

#[test]
fn ask_handles_empty_prompt_and_backend_or_speaker_errors() {
    let speaker = Arc::new(StubSpeaker {
        spoken: Mutex::new(Vec::new()),
        fail: false,
    });
    let ok_brain = Arc::new(StubBrain {
        result: Ok("ok".to_owned()),
    });
    let assistant = Assistant::new(ok_brain, speaker.clone(), false);
    assert!(matches!(
        block_on(assistant.ask("   ")),
        Err(AssistantError::Brain(BrainError::EmptyPrompt))
    ));

    let bad_brain = Arc::new(StubBrain {
        result: Err("offline".to_owned()),
    });
    let assistant = Assistant::new(bad_brain, speaker, false);
    assert!(matches!(
        block_on(assistant.ask("ping")),
        Err(AssistantError::Brain(BrainError::Backend(_)))
    ));
    assert_eq!(assistant.snapshot().state, AssistantState::Idle);

    let bad_speaker = Arc::new(StubSpeaker {
        spoken: Mutex::new(Vec::new()),
        fail: true,
    });
    let ok_brain = Arc::new(StubBrain {
        result: Ok("ok".to_owned()),
    });
    let assistant = Assistant::new(ok_brain, bad_speaker, true);
    assert!(matches!(
        block_on(assistant.ask("ping")),
        Err(AssistantError::Speaker(SpeakerError::Output(_)))
    ));
    assert_eq!(assistant.snapshot().state, AssistantState::Idle);
}
