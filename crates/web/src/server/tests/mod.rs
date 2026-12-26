//! Unit tests for `heyu_web::server`.

use std::sync::Arc;

use heyu_core::assistant::Assistant;
use heyu_core::ports::{BoxFuture, Brain, BrainError, Reply, Speaker, SpeakerError};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

use super::serve;

struct EchoBrain {
    fail: bool,
}

impl Brain for EchoBrain {
    fn name(&self) -> &'static str {
        "echo"
    }

    fn ask<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, Result<Reply, BrainError>> {
        let prompt = prompt.to_owned();
        let fail = self.fail;
        Box::pin(async move {
            if fail {
                return Err(BrainError::Backend("boom".to_owned()));
            }
            Ok(Reply {
                text: format!("echo:{prompt}"),
                backend: "echo".to_owned(),
            })
        })
    }
}

struct NoopSpeaker;

impl Speaker for NoopSpeaker {
    fn speak<'a>(&'a self, _text: &'a str) -> BoxFuture<'a, Result<(), SpeakerError>> {
        Box::pin(async { Ok(()) })
    }
}

async fn raw_http(addr: std::net::SocketAddr, req: &str) -> String {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream.write_all(req.as_bytes()).await.unwrap();
    stream.shutdown().await.unwrap();
    let mut buf = String::new();
    stream.read_to_string(&mut buf).await.unwrap();
    buf
}

#[tokio::test]
async fn serves_index_health_status_and_ask_endpoints() {
    let assistant = Arc::new(Assistant::new(
        Arc::new(EchoBrain { fail: false }),
        Arc::new(NoopSpeaker),
        false,
    ));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = oneshot::channel::<()>();

    let task = tokio::spawn(async move {
        serve(listener, assistant, async {
            rx.await.unwrap();
        })
        .await
        .unwrap();
    });

    let root = raw_http(
        addr,
        "GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(root.contains("200 OK"));
    assert!(root.contains("<title>heyu"));

    let health = raw_http(
        addr,
        "GET /api/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(health.contains("200 OK"));
    assert!(health.ends_with("ok"));

    let body = r#"{"prompt":"hi"}"#;
    let ask_req = format!(
        "POST /api/ask HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let ask_resp = raw_http(addr, &ask_req).await;
    assert!(ask_resp.contains("200 OK"));
    assert!(ask_resp.contains("echo:hi"));

    let bad_body = r#"{"prompt":"  "}"#;
    let bad_req = format!(
        "POST /api/ask HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{bad_body}",
        bad_body.len()
    );
    let bad_resp = raw_http(addr, &bad_req).await;
    assert!(bad_resp.contains("400 Bad Request"));

    let status = raw_http(
        addr,
        "GET /api/status HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(status.contains("200 OK"));
    assert!(status.contains("echo:hi"));

    tx.send(()).unwrap();
    task.await.unwrap();
}

#[tokio::test]
async fn ask_returns_bad_gateway_on_backend_error() {
    let assistant = Arc::new(Assistant::new(
        Arc::new(EchoBrain { fail: true }),
        Arc::new(NoopSpeaker),
        false,
    ));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = oneshot::channel::<()>();

    let task = tokio::spawn(async move {
        serve(listener, assistant, async {
            rx.await.unwrap();
        })
        .await
        .unwrap();
    });

    let body = r#"{"prompt":"hi"}"#;
    let req = format!(
        "POST /api/ask HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let resp = raw_http(addr, &req).await;
    assert!(resp.contains("502 Bad Gateway"));

    tx.send(()).unwrap();
    task.await.unwrap();
}
