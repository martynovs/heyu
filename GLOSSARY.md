# heyu

A native macOS voice assistant daemon with a menu bar presence and embedded web UI, backed by the local `agy` CLI (and pluggable Realtime voice backends).

## Table of Contents

- [Language](#language)
  - **A**: Activation, AEC, Agy brain, Assistant
  - **B**: Barge-in, Brain
  - **C**: Cancellation, Config directory, Conversation
  - **D**: Daemon
  - **E**: Embedded web UI, Explicit cancel
  - **H**: History store, Hotkey
  - **I**: Idle timeout
  - **L**: Loopback-only boundary
  - **M**: Menu bar item, Mic capture
  - **P**: Prompt
  - **R**: Realtime brain, Reply
  - **S**: Session, Speech-onset barge-in, Speaker, State, STT
  - **T**: TTS, Turn
  - **U**: Utterance
  - **V**: VAD
  - **W**: Wake word, Wake-word barge-in

## Language

**Activation**:
The signal that transitions the daemon from `Idle` to `Listening`. Supported activations are a global **Hotkey**, an always-on **Wake word**, or an explicit Web UI / CLI trigger.
_Avoid_: Trigger, invocation

**AEC**:
Acoustic echo cancellation that subtracts `heyu`'s own **TTS** playback from the microphone input stream so wake-word detection and **VAD** only react to external speech. Provided natively on macOS by CoreAudio `VoiceProcessingIO` (with WebRTC AEC3 as a software fallback).

**Agy brain**:
The default **Brain** implementation (`heyu-brain::agy::AgyBrain`). It invokes the local `agy` CLI using the user's Antigravity subscription in full-agent mode (`--dangerously-skip-permissions` / auto-approve) with persistent **Conversation** IDs and NDJSON streaming (`--input-format stream-json --output-format stream-json`).
_Avoid_: Wrapper, proxy

**Assistant**:
The pure domain coordinator (`heyu_core::assistant::Assistant`) that owns the **State** machine, active **Session**, and **Turn** lifecycle across **Brain**, **Speaker**, and **History store** boundaries.

**Barge-in**:
Interrupting the assistant while it is `Speaking` (or `Thinking`) via **Hotkey**, **Wake-word barge-in**, or **Speech-onset barge-in**. Barge-in immediately stops **TTS** playback and transitions to `Listening`, while leaving any in-flight `agy` agent tool calls to finish safely unless **Explicit cancel** is invoked.
_Avoid_: Override, cut-in

**Brain**:
The trait boundary (`heyu_core::ports::Brain`) that accepts a **Prompt** (and optional **Conversation** ID) and returns or streams a **Reply**. Concrete implementations are **Agy brain** and future **Realtime brain** adapters.
_Avoid_: Model, provider, engine

**Cancellation**:
Stopping in-progress work. Split into two distinct actions: **Barge-in** (stops speech output immediately, preserves in-flight agent tool integrity) and **Explicit cancel** (terminates an in-flight **Brain** turn and any pending speech).

**Config directory**:
`~/.config/heyu` (overridable via `--config`). Holds `config.toml` and local runtime preferences. Never stores raw microphone recordings.

**Conversation**:
An `agy` conversation thread identified by its upstream conversation ID (`agy --conversation <id>`). One **Session** maps to one **Conversation** until the **Idle timeout** expires or the user explicitly starts a new thread.
_Avoid_: Chat, context

**Daemon**:
The long-running `heyu` process (`heyu-daemon`) that hosts the CoreAudio voice loop, the native macOS **Menu bar item**, the global **Hotkey** listener, and the loopback-only **Embedded web UI**.
_Avoid_: Server, agent, background worker

**Embedded web UI**:
The lightweight HTML/CSS/JS dashboard compiled directly into the `heyu` binary (`heyu-web`) with zero Node/npm build dependency. Served strictly over the **Loopback-only boundary**.

**Explicit cancel**:
A user-initiated abort (dedicated cancel hotkey, menu bar "Cancel Turn", or Web UI cancel button) that sends termination to an in-flight **Agy brain** process as well as stopping **TTS**. Distinct from **Barge-in**.

**History store**:
The pluggable persistence boundary (`HistoryStore`) that mirrors **Session** and **Turn** metadata alongside `agy`'s own conversation store. Ships with SQLite as the default local backend, with optional PostgreSQL and ClickHouse adapters.
_Avoid_: Ledger, cache, log store

**Hotkey**:
A macOS global keyboard shortcut registered by the **Daemon** that triggers **Activation** (or **Barge-in** while `Speaking`).

**Idle timeout**:
The configurable duration of inactivity (default 10 minutes) after which the next **Activation** starts a fresh **Conversation** instead of resuming the previous `agy` conversation ID.

**Loopback-only boundary**:
The strict network invariant enforced by `heyu-web`: the HTTP server accepts only loopback bind addresses (`127.0.0.1` or `::1`) and refuses to start on any non-loopback interface (`0.0.0.0`, LAN IPs). This protects full-agent execution without needing LAN authentication.

**Menu bar item**:
The native macOS `NSStatusItem` owned by `heyu-daemon` showing live **State** (`Idle`, `Listening`, `Thinking`, `Speaking`, `Muted`), quick mute/unmute, start listening, cancel turn, and "Open Web UI".

**Mic capture**:
The CoreAudio input pipeline (`heyu-audio`) producing 16 kHz mono `s16le` PCM frames in RAM. Audio frames are never written to disk by default.

**Prompt**:
Normalized user text submitted to a **Brain**, produced either by **STT** from a spoken **Utterance** or typed in the CLI / **Embedded web UI**.

**Realtime brain**:
A planned **Brain** backend speaking native bidirectional audio protocols (Gemini Live, OpenAI Realtime) behind the same trait boundary once API keys are configured.

**Reply**:
The assistant's text (and optional streaming sentence chunks) returned by a **Brain** for a single **Turn**.

**Session**:
A logical multi-turn interaction tracked by `heyu` (spanning one or more **Turn**s, bound to one **Conversation** ID, and closed on **Idle timeout** or manual reset).

**Speaker**:
The audio output boundary (`heyu_core::ports::Speaker`) that synthesizes and plays **Reply** text (or streams PCM) and supports immediate stop on **Barge-in**.

**Speech-onset barge-in**:
Automatic **Barge-in** triggered when **VAD** detects sustained human speech on the **AEC**-cleaned microphone stream during `Speaking`.

**State**:
The assistant lifecycle phase: `Idle`, `Listening`, `Thinking`, or `Speaking`. Displayed identically in the **Menu bar item** and **Embedded web UI**.

**STT**:
Local speech-to-text on Apple Silicon (e.g., `whisper.cpp` / Apple Speech) converting a captured **Utterance** into a **Prompt**.

**TTS**:
Text-to-speech playback (`heyu-audio`), starting with macOS native speech synthesis (`say` / `AVSpeechSynthesizer`) and supporting sentence-level streaming.

**Turn**:
One prompt/reply exchange inside a **Session**, recorded in the **History store** with timestamps, backend name, and outcome.
_Avoid_: Request, message, job

**Utterance**:
A bounded segment of captured microphone speech (in RAM only) from **Activation** until end-of-speech **VAD** silence.

**VAD**:
Voice activity detection (e.g., Silero VAD) used both to detect end-of-speech during `Listening` and to drive **Speech-onset barge-in** during `Speaking`.

**Wake word**:
An always-on local keyword detector (OpenWakeWord / KWS) running on 16 kHz PCM frames to trigger **Activation** hands-free.

**Wake-word barge-in**:
**Barge-in** triggered when the **Wake word** is detected on the **AEC**-cleaned microphone stream while `Speaking`.
