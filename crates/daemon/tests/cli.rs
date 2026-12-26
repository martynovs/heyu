//! End-to-end CLI integration tests exercising the compiled `heyu` binary.

use std::process::Command;

#[test]
fn binary_runs_status_ask_and_reports_errors() {
    let bin = env!("CARGO_BIN_EXE_heyu");

    let ok = Command::new(bin)
        .args(["--mute", "status"])
        .output()
        .unwrap();
    assert!(ok.status.success());
    let stdout = String::from_utf8_lossy(&ok.stdout);
    assert!(stdout.contains("\"backend\": \"agy\""));

    let ask = Command::new(bin)
        .args(["--mute", "--agy-bin", "/bin/echo", "ask", "hello"])
        .output()
        .unwrap();
    assert!(ask.status.success());
    assert!(String::from_utf8_lossy(&ask.stdout).contains("hello"));

    let err = Command::new(bin)
        .args(["--config", "/nonexistent-heyu-config.toml", "status"])
        .output()
        .unwrap();
    assert!(!err.status.success());
    assert!(String::from_utf8_lossy(&err.stderr).contains("error:"));

    let child = Command::new(bin)
        .args(["--mute", "run", "--listen", "127.0.0.1:0"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id().to_string();
    std::thread::sleep(std::time::Duration::from_millis(150));
    let kill = Command::new("/bin/kill")
        .args(["-INT", &pid])
        .status()
        .unwrap();
    assert!(kill.success());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("stopped (127.0.0.1:"));
}
