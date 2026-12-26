//! HTTP route handlers for health, status, prompt turns, and the embedded web UI.
//!
//! All state is shared via `Arc<Assistant>` so the menu bar and web UI stay in sync.

use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use heyu_core::assistant::{Assistant, AssistantError, StatusSnapshot};
use heyu_core::ports::BrainError;
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;

const INDEX_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>heyu — macOS Assistant</title>
<style>
  body { font-family: -apple-system, BlinkMacSystemFont, sans-serif; max-width: 720px; margin: 2rem auto; padding: 0 1rem; background: #111; color: #eee; }
  h1 { margin-bottom: .25rem; }
  .meta { color: #999; margin-bottom: 1.5rem; }
  form { display: flex; gap: .5rem; margin-bottom: 1.5rem; }
  input { flex: 1; padding: .6rem .8rem; border-radius: 8px; border: 1px solid #333; background: #1c1c1e; color: #fff; font-size: 1rem; }
  button { padding: .6rem 1.2rem; border-radius: 8px; border: 0; background: #0a84ff; color: #fff; font-size: 1rem; cursor: pointer; }
  .turn { background: #1c1c1e; border-radius: 10px; padding: .8rem 1rem; margin-bottom: .75rem; }
  .q { font-weight: 600; margin-bottom: .4rem; }
  .a { white-space: pre-wrap; color: #d1d1d6; }
</style>
</head>
<body>
  <h1>heyu</h1>
  <div id="meta" class="meta">Connecting…</div>
  <form id="f"><input id="p" placeholder="Ask heyu anything…" autocomplete="off" /><button type="submit">Ask</button></form>
  <div id="log"></div>
<script>
const meta = document.getElementById('meta');
const log = document.getElementById('log');
async function refresh() {
  const s = await (await fetch('/api/status')).json();
  meta.textContent = `State: ${s.state} · Backend: ${s.backend} · Speech: ${s.speak_replies ? 'on' : 'off'}`;
  log.innerHTML = s.history.slice().reverse().map(t =>
    `<div class="turn"><div class="q">${escapeHtml(t.prompt)}</div><div class="a">${escapeHtml(t.reply)}</div></div>`
  ).join('');
}
function escapeHtml(s) { return s.replace(/[&<>"]/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c])); }
document.getElementById('f').addEventListener('submit', async (e) => {
  e.preventDefault();
  const inp = document.getElementById('p');
  const prompt = inp.value.trim();
  if (!prompt) return;
  inp.value = '';
  await fetch('/api/ask', { method: 'POST', headers: {'content-type':'application/json'}, body: JSON.stringify({ prompt }) });
  await refresh();
});
refresh();
setInterval(refresh, 3000);
</script>
</body>
</html>
"#;

/// JSON payload accepted by `POST /api/ask`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AskRequest {
    /// Prompt text to send to the active brain.
    pub prompt: String,
}

/// JSON payload returned by `POST /api/ask`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskResponse {
    /// Assistant reply text.
    pub reply: String,
    /// Backend that answered the prompt.
    pub backend: String,
}

/// Builds the Axum router wired to the shared [`Assistant`].
pub fn router(assistant: Arc<Assistant>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/status", get(status))
        .route("/api/ask", post(ask))
        .with_state(assistant)
}

/// Serves the HTTP API and web UI on an already-bound [`TcpListener`] until `shutdown` resolves.
pub async fn serve<F>(
    listener: TcpListener,
    assistant: Arc<Assistant>,
    shutdown: F,
) -> std::io::Result<()>
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    axum::serve(listener, router(assistant))
        .with_graceful_shutdown(shutdown)
        .await
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn health() -> &'static str {
    "ok"
}

async fn status(State(assistant): State<Arc<Assistant>>) -> Json<StatusSnapshot> {
    Json(assistant.snapshot())
}

async fn ask(
    State(assistant): State<Arc<Assistant>>,
    Json(req): Json<AskRequest>,
) -> impl IntoResponse {
    match assistant.ask(&req.prompt).await {
        Ok(reply) => (
            StatusCode::OK,
            Json(serde_json::json!(AskResponse {
                reply: reply.text,
                backend: reply.backend
            })),
        ),
        Err(AssistantError::Brain(BrainError::EmptyPrompt)) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "prompt must not be empty" })),
        ),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": err.to_string() })),
        ),
    }
}
