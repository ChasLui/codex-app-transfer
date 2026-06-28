use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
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
    /// Start MCP stdio server for web_fetch/web_search tools.
    Mcp {
        #[command(subcommand)]
        command: McpCommand,
    },
}

#[derive(Subcommand)]
enum McpCommand {
    /// Run MCP stdio server for web_fetch + web_search.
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
    let mut stdout = std::io::stdout();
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
                write_json_line(&mut stdout, &rpc_error(Value::Null, -32700, "Parse error"))?;
                continue;
            }
        };
        let resp = rt.block_on(handle_mcp_request(req, config_path.as_deref()));
        if let Some(resp) = resp {
            write_json_line(&mut stdout, &resp)?;
        }
    }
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
            "result": { "tools": [web_fetch_tool_def(), web_search_tool_def()] }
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

fn write_json_line(stdout: &mut std::io::Stdout, value: &Value) -> Result<()> {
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
    use super::truncate;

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
}
