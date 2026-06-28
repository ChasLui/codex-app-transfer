use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand};
use codex_app_transfer_adapters::responses::read_tool_artifact_raw;
use codex_app_transfer_http::{web_fetch, web_search, WebFetchBackend};
use codex_app_transfer_proxy::{build_router, SharedResolver, StaticResolver};
use codex_app_transfer_registry::{
    config_file, load_raw_config, schema::Config, schema::DEFAULT_WEB_FETCH_BACKEND,
};
use serde_json::{json, Value};

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 18080;
const MAX_MCP_TEXT_CHARS: usize = 100_000;

#[derive(Parser)]
#[command(
    name = "codex-app-transfer-headless",
    version,
    about = "Headless core entrypoints"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Start the headless proxy wrapper CLI.
    Serve {
        #[arg(long, default_value = DEFAULT_HOST)]
        host: String,
        #[arg(long, default_value_t = DEFAULT_PORT)]
        port: u16,
        /// Optional config.json path. Defaults to ~/.codex-app-transfer/config.json.
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// Start MCP stdio server for web_fetch/web_search/read_tool_artifact tools.
    Mcp {
        #[command(subcommand)]
        command: McpCommand,
    },
}

#[derive(Subcommand)]
enum McpCommand {
    /// Run MCP stdio server for web_fetch + web_search + read_tool_artifact.
    ServeWebfetch {
        /// Optional config.json path. Defaults to ~/.codex-app-transfer/config.json.
        #[arg(long)]
        config: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Serve { host, port, config } => {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .context("failed to build tokio runtime")?;
            rt.block_on(run_headless_proxy(&host, port, config))
        }
        Command::Mcp {
            command: McpCommand::ServeWebfetch { config },
        } => run_mcp_stdio(config),
    }
}

async fn run_headless_proxy(host: &str, port: u16, config_path: Option<PathBuf>) -> Result<()> {
    let cfg = load_config(config_path.as_deref())?;
    let resolver = StaticResolver::new(
        cfg.gateway_api_key.clone(),
        cfg.providers.clone(),
        cfg.active_provider.clone(),
    );
    let shared: SharedResolver = Arc::new(resolver);
    let router = build_router(shared);
    let listener = tokio::net::TcpListener::bind((host, port))
        .await
        .with_context(|| format!("failed to bind {host}:{port}"))?;
    eprintln!("[headless] proxy listening on http://{host}:{port}");
    axum::serve(listener, router)
        .await
        .context("proxy server exited with error")
}

fn run_mcp_stdio(config_path: Option<PathBuf>) -> Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .context("failed to build tokio runtime for MCP server")?;

    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    let writer = std::thread::spawn(move || -> Result<()> {
        let mut stdout = stdout;
        for resp in rx {
            write_json_line(&mut stdout, &resp)?;
        }
        Ok(())
    });
    let mut tasks = Vec::new();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[headless-mcp] stdin read error: {e}");
                continue;
            }
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(_) => {
                tx.send(rpc_error(Value::Null, -32700, "Parse error"))
                    .context("failed to queue JSON-RPC parse error response")?;
                continue;
            }
        };
        let tx = tx.clone();
        let config_path = config_path.clone();
        tasks.push(rt.spawn(async move {
            if let Some(resp) = handle_mcp_request(req, config_path.as_deref()).await {
                let _ = tx.send(resp);
            }
        }));
    }
    drop(tx);
    rt.block_on(async {
        for task in tasks {
            task.await
                .map_err(|e| anyhow!("MCP request task failed: {e}"))?;
        }
        Ok::<(), anyhow::Error>(())
    })?;
    writer
        .join()
        .map_err(|_| anyhow!("MCP stdout writer thread panicked"))??;
    Ok(())
}

async fn handle_mcp_request(req: Value, config_path: Option<&Path>) -> Option<Value> {
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": req
                    .get("params")
                    .and_then(|p| p.get("protocolVersion"))
                    .and_then(Value::as_str)
                    .unwrap_or("2025-11-25"),
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": {
                    "name": "cat-headless-webfetch",
                    "version": env!("CARGO_PKG_VERSION"),
                }
            }
        })),
        "notifications/initialized" | "notifications/cancelled" => None,
        "ping" => Some(json!({"jsonrpc":"2.0","id":id,"result":{}})),
        "tools/list" => Some(json!({
            "jsonrpc":"2.0",
            "id": id,
            "result": {
                "tools": [
                    web_fetch_tool_def(),
                    web_search_tool_def(),
                    read_tool_artifact_tool_def()
                ]
            }
        })),
        "tools/call" => Some(handle_tool_call(id, req.get("params"), config_path).await),
        _ => Some(rpc_error(
            id,
            -32601,
            &format!("Method not found: {method}"),
        )),
    }
}

async fn handle_tool_call(id: Value, params: Option<&Value>, config_path: Option<&Path>) -> Value {
    let name = params
        .and_then(|p| p.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let args = params
        .and_then(|p| p.get("arguments"))
        .cloned()
        .unwrap_or(Value::Null);
    match name {
        "web_fetch" => {
            let url = args.get("url").and_then(Value::as_str).unwrap_or("").trim();
            if url.is_empty() {
                return tool_error(id, "missing required argument: url");
            }
            let backend = current_backend(config_path);
            match web_fetch(backend, url).await {
                Ok(outcome) => tool_ok(id, &truncate(&outcome.content, MAX_MCP_TEXT_CHARS)),
                Err(e) => tool_error(id, &format!("web_fetch failed: {e}")),
            }
        }
        "web_search" => {
            let query = args
                .get("query")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if query.is_empty() {
                return tool_error(id, "missing required argument: query");
            }
            let max_results = args
                .get("max_results")
                .and_then(Value::as_u64)
                .map(|v| v as usize)
                .unwrap_or(10);
            let page = args
                .get("page")
                .and_then(Value::as_u64)
                .map(|v| v as usize)
                .unwrap_or(1);
            match web_search(&query, max_results, page).await {
                Ok(results) => {
                    let mut body = format!("web_search \"{query}\" page {page}:\n\n");
                    for (idx, row) in results.iter().enumerate() {
                        body.push_str(&format!(
                            "{}. {}\n{}\n{}\n\n",
                            idx + 1,
                            row.title,
                            row.url,
                            row.snippet
                        ));
                    }
                    tool_ok(id, &truncate(&body, MAX_MCP_TEXT_CHARS))
                }
                Err(e) => tool_error(id, &format!("web_search failed: {e}")),
            }
        }
        "read_tool_artifact" => {
            let artifact_id = args
                .get("artifact_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if artifact_id.is_empty() {
                return tool_error(id, "missing required argument: artifact_id");
            }
            match read_tool_artifact_raw(artifact_id) {
                Ok(Some(raw)) => tool_ok(id, &raw),
                Ok(None) => tool_error(
                    id,
                    &format!(
                        "read_tool_artifact miss: no stored artifact found for artifact_id \
                         \"{artifact_id}\". Continue from the excerpt you already have; do not rerun \
                         the original tool unless the user explicitly asks for that."
                    ),
                ),
                Err(e) => tool_error(
                    id,
                    &format!(
                        "read_tool_artifact temporarily failed for artifact_id \"{artifact_id}\": \
                         {e}. Retry the same artifact_id instead of rerunning the original tool."
                    ),
                ),
            }
        }
        _ => rpc_error(id, -32602, &format!("Unknown tool: {name}")),
    }
}

fn web_fetch_tool_def() -> Value {
    json!({
        "name": "web_fetch",
        "description": "Fetch full page content from a URL.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": { "type": "string", "description": "Absolute http(s) URL" }
            },
            "required": ["url"]
        }
    })
}

fn web_search_tool_def() -> Value {
    json!({
        "name": "web_search",
        "description": "Search the web and return structured result links.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Search query" },
                "max_results": { "type": "integer", "minimum": 1, "maximum": 50 },
                "page": { "type": "integer", "minimum": 1 }
            },
            "required": ["query"]
        }
    })
}

fn read_tool_artifact_tool_def() -> Value {
    json!({
        "name": "read_tool_artifact",
        "description": "Read the full untruncated text stored for a compressed tool output artifact.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "artifact_id": {
                    "type": "string",
                    "description": "Artifact ID from a compressed tool output summary"
                }
            },
            "required": ["artifact_id"]
        }
    })
}

fn current_backend(config_path: Option<&Path>) -> WebFetchBackend {
    let default_backend =
        WebFetchBackend::parse(DEFAULT_WEB_FETCH_BACKEND).unwrap_or(WebFetchBackend::Auto);
    let cfg = load_config(config_path).ok();
    let value = cfg
        .as_ref()
        .map(|c| c.settings.web_fetch_backend.as_str())
        .unwrap_or(DEFAULT_WEB_FETCH_BACKEND);
    WebFetchBackend::parse(value).unwrap_or(default_backend)
}

fn load_config(config_path: Option<&Path>) -> Result<Config> {
    let path = match config_path {
        Some(path) => path.to_path_buf(),
        None => config_file().context("cannot resolve default config path")?,
    };
    let raw =
        load_raw_config(&path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_value(raw).context("invalid config schema")
}

fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

fn tool_ok(id: Value, text: &str) -> Value {
    json!({
        "jsonrpc":"2.0",
        "id":id,
        "result":{
            "content":[{"type":"text","text":text}],
            "isError": false
        }
    })
}

fn tool_error(id: Value, message: &str) -> Value {
    json!({
        "jsonrpc":"2.0",
        "id":id,
        "result":{
            "content":[{"type":"text","text":message}],
            "isError": true
        }
    })
}

fn write_json_line<W: Write>(stdout: &mut W, value: &Value) -> Result<()> {
    serde_json::to_writer(&mut *stdout, value).context("failed to encode JSON-RPC response")?;
    stdout
        .write_all(b"\n")
        .context("failed to write JSON-RPC line")?;
    stdout.flush().context("failed to flush JSON-RPC response")
}

fn truncate(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_owned();
    }
    let mut out: String = s.chars().take(max_chars).collect();
    out.push_str(&format!(
        "\n\n[truncated to {max_chars} chars from {count}]"
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn test_config_with_backend(backend: &str) -> Config {
        let mut cfg = Config::default();
        cfg.settings.web_fetch_backend = backend.to_owned();
        cfg
    }

    fn write_config(cfg: &Config) -> (tempfile::TempDir, PathBuf) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.json");
        std::fs::write(&path, serde_json::to_vec(cfg).unwrap()).unwrap();
        (dir, path)
    }

    #[test]
    fn cli_parses_serve_flags() {
        let cli = Cli::try_parse_from([
            "codex-app-transfer-headless",
            "serve",
            "--host",
            "0.0.0.0",
            "--port",
            "19090",
            "--config",
            "/tmp/config.json",
        ])
        .unwrap();

        match cli.command {
            Command::Serve { host, port, config } => {
                assert_eq!(host, "0.0.0.0");
                assert_eq!(port, 19090);
                assert_eq!(config, Some(PathBuf::from("/tmp/config.json")));
            }
            _ => panic!("expected serve command"),
        }
    }

    #[test]
    fn cli_parses_mcp_stdio_subcommand() {
        let cli = Cli::try_parse_from([
            "codex-app-transfer-headless",
            "mcp",
            "serve-webfetch",
            "--config",
            "/tmp/webfetch.json",
        ])
        .unwrap();

        match cli.command {
            Command::Mcp {
                command: McpCommand::ServeWebfetch { config },
            } => {
                assert_eq!(config, Some(PathBuf::from("/tmp/webfetch.json")));
            }
            _ => panic!("expected mcp serve-webfetch command"),
        }
    }

    #[test]
    fn truncate_keeps_short_strings() {
        assert_eq!(truncate("abc", 10), "abc");
    }

    #[test]
    fn truncate_appends_suffix() {
        let out = truncate("abcdef", 3);
        assert!(out.starts_with("abc"));
        assert!(out.contains("truncated to 3 chars"));
    }

    #[test]
    fn truncate_counts_unicode_chars() {
        let out = truncate("你好世界", 2);
        assert!(out.starts_with("你好"));
        assert!(out.contains("truncated to 2 chars from 4"));
    }

    #[test]
    fn load_config_reads_valid_file() {
        let (_dir, path) = write_config(&test_config_with_backend("headless"));
        let cfg = load_config(Some(&path)).unwrap();
        assert_eq!(cfg.settings.web_fetch_backend, "headless");
    }

    #[test]
    fn current_backend_reads_configured_backend() {
        let (_dir, path) = write_config(&test_config_with_backend("wreq"));
        assert_eq!(current_backend(Some(&path)), WebFetchBackend::Wreq);
    }

    #[test]
    fn current_backend_falls_back_for_invalid_or_missing_config() {
        let (_dir, invalid_path) = write_config(&test_config_with_backend("off"));
        assert_eq!(current_backend(Some(&invalid_path)), WebFetchBackend::Auto);

        let missing = PathBuf::from("/definitely/missing/config.json");
        assert_eq!(current_backend(Some(&missing)), WebFetchBackend::Auto);
    }

    #[test]
    fn write_json_line_emits_json_with_newline() {
        let mut stdout = Vec::new();
        write_json_line(&mut stdout, &json!({"jsonrpc":"2.0","id":1})).expect("write json line");
        let raw = String::from_utf8(stdout).unwrap();
        assert!(raw.ends_with('\n'));
        let parsed: Value = serde_json::from_str(raw.trim_end()).unwrap();
        assert_eq!(parsed, json!({"jsonrpc":"2.0","id":1}));
    }

    #[tokio::test]
    async fn initialize_echoes_protocol_version() {
        let resp = handle_mcp_request(
            json!({
                "jsonrpc": "2.0",
                "id": 7,
                "method": "initialize",
                "params": { "protocolVersion": "2024-11-05" }
            }),
            None,
        )
        .await
        .expect("initialize response");

        assert_eq!(resp["id"], 7);
        assert_eq!(resp["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(
            resp["result"]["serverInfo"]["name"],
            "cat-headless-webfetch"
        );
    }

    #[tokio::test]
    async fn notifications_do_not_emit_responses() {
        let resp = handle_mcp_request(
            json!({
                "jsonrpc": "2.0",
                "method": "notifications/initialized"
            }),
            None,
        )
        .await;
        assert!(resp.is_none());
    }

    #[tokio::test]
    async fn tools_list_exposes_web_fetch_and_web_search() {
        let resp = handle_mcp_request(
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/list"
            }),
            None,
        )
        .await
        .expect("tools/list response");

        let tools = resp["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 3);
        assert_eq!(tools[0]["name"], "web_fetch");
        assert_eq!(tools[1]["name"], "web_search");
        assert_eq!(tools[2]["name"], "read_tool_artifact");
    }

    #[tokio::test]
    async fn tools_call_validates_required_arguments() {
        let fetch = handle_mcp_request(
            json!({
                "jsonrpc": "2.0",
                "id": 11,
                "method": "tools/call",
                "params": {
                    "name": "web_fetch",
                    "arguments": {}
                }
            }),
            None,
        )
        .await
        .expect("fetch error response");
        assert_eq!(fetch["result"]["isError"], true);
        assert_eq!(
            fetch["result"]["content"][0]["text"],
            "missing required argument: url"
        );

        let search = handle_mcp_request(
            json!({
                "jsonrpc": "2.0",
                "id": 12,
                "method": "tools/call",
                "params": {
                    "name": "web_search",
                    "arguments": { "query": "   " }
                }
            }),
            None,
        )
        .await
        .expect("search error response");
        assert_eq!(search["result"]["isError"], true);
        assert_eq!(
            search["result"]["content"][0]["text"],
            "missing required argument: query"
        );
    }

    #[tokio::test]
    async fn unknown_method_and_tool_return_rpc_errors() {
        let method = handle_mcp_request(
            json!({
                "jsonrpc": "2.0",
                "id": 13,
                "method": "does/not/exist"
            }),
            None,
        )
        .await
        .expect("unknown method response");
        assert_eq!(method["error"]["code"], -32601);
        assert_eq!(
            method["error"]["message"],
            "Method not found: does/not/exist"
        );

        let tool = handle_mcp_request(
            json!({
                "jsonrpc": "2.0",
                "id": 14,
                "method": "tools/call",
                "params": {
                    "name": "unknown_tool",
                    "arguments": {}
                }
            }),
            None,
        )
        .await
        .expect("unknown tool response");
        assert_eq!(tool["error"]["code"], -32602);
        assert_eq!(tool["error"]["message"], "Unknown tool: unknown_tool");
    }
}
