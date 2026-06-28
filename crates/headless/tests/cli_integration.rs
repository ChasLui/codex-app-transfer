use std::io::Write;
use std::process::{Command, Output, Stdio};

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

fn stdout_frames(output: &Output) -> Vec<Value> {
    String::from_utf8(output.stdout.clone())
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).expect("valid JSON-RPC frame"))
        .collect()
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
    assert_eq!(frames[0]["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(frames[1]["result"], json!({}));

    let tools = frames[2]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[0]["name"], "web_fetch");
    assert_eq!(tools[1]["name"], "web_search");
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
    assert_eq!(frames[0]["error"]["code"], -32700);
    assert_eq!(frames[1]["result"]["isError"], true);
    assert_eq!(
        frames[1]["result"]["content"][0]["text"],
        "missing required argument: url"
    );
    assert_eq!(frames[2]["error"]["code"], -32601);
}
