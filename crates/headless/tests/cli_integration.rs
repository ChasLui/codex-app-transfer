use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::Duration;

use codex_app_transfer_adapters::responses::ToolArtifactStore;
use codex_app_transfer_registry::HOME_OVERRIDE_ENV;
use serde_json::{json, Value};

fn headless_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_codex-app-transfer-headless"))
}

fn run_mcp(input_lines: &[Value]) -> Output {
    let mut child = headless_bin()
        .args(["mcp", "serve-webfetch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn headless mcp binary");

    {
        let mut stdin = child.stdin.take().expect("child stdin");
        for line in input_lines {
            writeln!(stdin, "{}", serde_json::to_string(line).unwrap()).unwrap();
        }
    }

    child.wait_with_output().expect("wait for mcp process")
}

fn run_mcp_with_env(input_lines: &[Value], envs: &[(&str, &std::path::Path)]) -> Output {
    let mut cmd = headless_bin();
    cmd.args(["mcp", "serve-webfetch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, value) in envs {
        cmd.env(key, value);
    }
    let mut child = cmd.spawn().expect("spawn headless mcp binary");

    {
        let mut stdin = child.stdin.take().expect("child stdin");
        for line in input_lines {
            writeln!(stdin, "{}", serde_json::to_string(line).unwrap()).unwrap();
        }
    }

    child.wait_with_output().expect("wait for mcp process")
}

fn stdout_frames(output: &Output) -> Vec<Value> {
    String::from_utf8(output.stdout.clone())
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).expect("valid JSON-RPC frame"))
        .collect()
}

fn frame_by_id<'a>(frames: &'a [Value], id: i64) -> &'a Value {
    frames
        .iter()
        .find(|frame| frame["id"] == json!(id))
        .unwrap_or_else(|| panic!("missing frame with id {id}: {frames:?}"))
}

#[test]
fn help_lists_headless_entrypoints() {
    let output = headless_bin().arg("--help").output().expect("run --help");
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Headless core entrypoints"));
    assert!(stdout.contains("serve"));
    assert!(stdout.contains("mcp"));
}

#[test]
fn serve_reports_missing_config_path() {
    let output = headless_bin()
        .args(["serve", "--config", "/definitely/missing/config.json"])
        .output()
        .expect("run serve");
    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("failed to read /definitely/missing/config.json"));
}

#[test]
fn mcp_stdio_supports_initialize_notifications_and_tools_list() {
    let output = run_mcp(&[
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2024-11-05" }
        }),
        json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "ping"
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/list"
        }),
    ]);
    assert!(output.status.success(), "{output:?}");

    let frames = stdout_frames(&output);
    assert_eq!(frames.len(), 3, "notifications should not emit frames");
    assert_eq!(
        frame_by_id(&frames, 1)["result"]["protocolVersion"],
        "2024-11-05"
    );
    assert_eq!(frame_by_id(&frames, 2)["result"], json!({}));

    let tools = frame_by_id(&frames, 3)["result"]["tools"]
        .as_array()
        .unwrap();
    assert_eq!(tools.len(), 3);
    assert_eq!(tools[0]["name"], "web_fetch");
    assert_eq!(tools[1]["name"], "web_search");
    assert_eq!(tools[2]["name"], "read_tool_artifact");
}

#[test]
fn mcp_stdio_returns_parse_and_validation_errors() {
    let mut child = headless_bin()
        .args(["mcp", "serve-webfetch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn headless mcp binary");

    {
        let mut stdin = child.stdin.take().expect("child stdin");
        writeln!(stdin, "{{not-json").unwrap();
        writeln!(
            stdin,
            "{}",
            serde_json::to_string(&json!({
                "jsonrpc": "2.0",
                "id": 9,
                "method": "tools/call",
                "params": {
                    "name": "web_fetch",
                    "arguments": {}
                }
            }))
            .unwrap()
        )
        .unwrap();
        writeln!(
            stdin,
            "{}",
            serde_json::to_string(&json!({
                "jsonrpc": "2.0",
                "id": 10,
                "method": "does/not/exist"
            }))
            .unwrap()
        )
        .unwrap();
    }

    let output = child.wait_with_output().expect("wait for mcp process");
    assert!(output.status.success(), "{output:?}");

    let frames = stdout_frames(&output);
    assert_eq!(frames.len(), 3);
    let parse_error = frames
        .iter()
        .find(|frame| frame["id"].is_null())
        .expect("parse error frame");
    assert_eq!(parse_error["error"]["code"], -32700);
    assert_eq!(frame_by_id(&frames, 9)["result"]["isError"], true);
    assert_eq!(
        frame_by_id(&frames, 9)["result"]["content"][0]["text"],
        "missing required argument: url"
    );
    assert_eq!(frame_by_id(&frames, 10)["error"]["code"], -32601);
}

#[test]
fn mcp_stdio_read_tool_artifact_round_trips_persisted_payload() {
    let home = tempfile::tempdir().expect("temp home");
    let db_path = home.path().join(".codex-app-transfer/tool_artifacts.db");
    let (store, warn) = ToolArtifactStore::with_db_path(
        8,
        Duration::from_secs(60),
        Duration::from_secs(30 * 24 * 3600),
        &db_path,
    );
    assert!(warn.is_none(), "db init warning: {warn:?}");
    let stored = store.save(
        Some("artifact_call"),
        "command_output",
        "FULL UNTRUNCATED PAYLOAD FROM ARTIFACT",
    );
    assert!(
        stored.persisted,
        "integration test needs a persisted artifact for cross-process retrieval"
    );

    let output = run_mcp_with_env(
        &[json!({
            "jsonrpc": "2.0",
            "id": 21,
            "method": "tools/call",
            "params": {
                "name": "read_tool_artifact",
                "arguments": { "artifact_id": stored.artifact_id }
            }
        })],
        &[(HOME_OVERRIDE_ENV, home.path())],
    );
    assert!(output.status.success(), "{output:?}");

    let frames = stdout_frames(&output);
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0]["result"]["isError"], false);
    assert_eq!(
        frames[0]["result"]["content"][0]["text"],
        "FULL UNTRUNCATED PAYLOAD FROM ARTIFACT"
    );
}

#[test]
fn mcp_stdio_ping_is_not_blocked_by_slow_tool_call() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind delayed server");
    let addr = listener.local_addr().expect("local addr");
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let mut request = [0_u8; 2048];
        let _ = stream.read(&mut request);
        thread::sleep(Duration::from_millis(350));
        let body = "slow page body";
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        )
        .expect("write delayed response");
    });

    let mut child = headless_bin()
        .args(["mcp", "serve-webfetch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn headless mcp binary");

    let mut stdin = child.stdin.take().expect("child stdin");
    let stdout = child.stdout.take().expect("child stdout");
    let mut stderr = child.stderr.take().expect("child stderr");
    let mut stdout = BufReader::new(stdout);

    writeln!(
        stdin,
        "{}",
        serde_json::to_string(&json!({
            "jsonrpc": "2.0",
            "id": 31,
            "method": "tools/call",
            "params": {
                "name": "web_fetch",
                "arguments": { "url": format!("http://{addr}/slow") }
            }
        }))
        .unwrap()
    )
    .unwrap();
    writeln!(
        stdin,
        "{}",
        serde_json::to_string(&json!({
            "jsonrpc": "2.0",
            "id": 32,
            "method": "ping"
        }))
        .unwrap()
    )
    .unwrap();
    stdin.flush().unwrap();

    let mut line = String::new();
    stdout.read_line(&mut line).expect("read first frame");
    let first: Value = serde_json::from_str(line.trim_end()).expect("first JSON frame");
    assert_eq!(
        first["id"], 32,
        "ping should complete before the slow tool call response: {first}"
    );
    assert_eq!(first["result"], json!({}));

    line.clear();
    stdout.read_line(&mut line).expect("read second frame");
    let second: Value = serde_json::from_str(line.trim_end()).expect("second JSON frame");
    assert_eq!(second["id"], 31);
    assert_eq!(second["result"]["isError"], false);
    assert!(second["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("slow page body"));

    drop(stdin);
    let status = child.wait().expect("wait for headless mcp");
    let mut stderr_text = String::new();
    stderr.read_to_string(&mut stderr_text).unwrap();
    assert!(status.success(), "stderr: {stderr_text}");
    server.join().expect("join delayed server");
}
