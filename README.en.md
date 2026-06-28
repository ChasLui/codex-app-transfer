# Codex App Transfer

> [!IMPORTANT]
> This repository is now **headless-only**. It keeps only the local proxy runtime,
> the wrapper CLI, and the MCP tool entrypoints.
> `frontend/`, `src-tauri/`, desktop windows/tray code, and related packaging assets are gone.

<p align="center">
  <a href="README.md">简体中文</a> |
  <a href="README.en.md">English</a> |
  <a href="CHANGELOG.md">Changelog</a> |
  <a href="https://cmochance.github.io/codex-app-transfer/">Code Graph</a>
</p>

## What this project is

Codex App Transfer is a local headless gateway for **OpenAI Codex and other Responses-compatible clients**:

- forwards `/responses` traffic to Chat Completions, Gemini Native, Anthropic Messages, Grok Web, and native Responses upstreams;
- preserves Codex-oriented protocol behavior around `previous_response_id`, tool-call replay, autocompact, and normalized error handling;
- ships a standalone wrapper CLI plus a separate MCP stdio entrypoint for `web_fetch` / `web_search`.

## Quick start

### Run the headless proxy

```bash
cargo run -p codex-app-transfer-headless -- serve --host 127.0.0.1 --port 18080
```

Default paths:

- `~/.codex-app-transfer/config.json`
- persistent session/artifact data under `~/.codex-app-transfer/`

### Run the MCP stdio tools

```bash
cargo run -p codex-app-transfer-headless -- mcp serve-webfetch
```

Currently exposed MCP tools:

- `web_fetch`
- `web_search`

### Build the release binary

```bash
make headless-bin
```

Artifact:

```text
target/release/codex-app-transfer-headless
```

## Remaining core capabilities

- **Local proxy and protocol translation**: Responses ↔ chat/gemini/anthropic/grok/native passthrough
- **Provider/model mapping**: OpenAI-style model names to real upstream IDs
- **Context handling**: history replay, compact, tool-output artifacting, retry normalization
- **Headless web tooling**: `web_fetch` / `web_search` via a standalone MCP entrypoint
- **Vendored skills**: `tools/superpowers/` remains in-repo for bundled skill distribution

## Repository map

```text
crates/headless/            wrapper CLI + MCP stdio entrypoints
crates/proxy/               axum proxy, routing, forwarding
crates/adapters/            protocol translation core
crates/registry/            config schema, provider presets, healing
crates/http/                fetch/search backends
crates/codex_integration/   ~/.codex integration and restore logic
crates/usage_tracker/       rollout usage aggregation
tools/superpowers/          vendored superpowers skill/plugin tree
xtask/                      fixture generation
```

## Quality gates

The project now validates only the headless Rust workspace:

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --no-fail-fast
```

## Maintenance notes

- Historical entries in `CHANGELOG.md` and `release-notes/` still mention the old desktop app; they are retained only as release history.
- `litellm/` remains a reference-only directory and must not be modified or removed directly.
- `tools/superpowers/` is vendored upstream content; see its `VENDOR.md` before refreshing it.

## Acknowledgements

- [`farion1231/cc-switch`](https://github.com/farion1231/cc-switch) — provider switching concept
- [`BerriAI/litellm`](https://github.com/BerriAI/litellm) — protocol translation model
- [`openai/codex`](https://github.com/openai/codex) — compact prompt skeleton
- [`Piebald-AI/claude-code-system-prompts`](https://github.com/Piebald-AI/claude-code-system-prompts) — prompt anchor bullets
- [`7as0nch/mimo2codex`](https://github.com/7as0nch/mimo2codex) — SSE behavior reference
- [`router-for-me/CLIProxyAPI`](https://github.com/router-for-me/CLIProxyAPI) — Gemini OAuth wire
- [`obra/superpowers`](https://github.com/obra/superpowers) — vendored skills tree
- [`ryoppippi/ccusage`](https://github.com/ryoppippi/ccusage) — usage parsing

For the full borrowing catalog, licenses, and file:line mapping, see [`ACKNOWLEDGEMENTS.md`](ACKNOWLEDGEMENTS.md).
