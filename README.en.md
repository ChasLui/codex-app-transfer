# Codex App Transfer

> [!IMPORTANT]
> This repository is now **headless-only**. It keeps only the local proxy runtime,
> the wrapper CLI, and the MCP tool entrypoints.
> `frontend/`, `src-tauri/`, desktop windows/tray code, and related packaging assets are gone.

<p align="center">
  <a href="README.md">简体中文</a> |
  <a href="README.en.md">English</a> |
  <a href="CHANGELOG.md">Changelog</a> |
  <a href="release-notes/README.md">Release notes</a> |
  <a href="https://cmochance.github.io/codex-app-transfer/">Code Graph</a>
</p>

## What this project is

Codex App Transfer is a local headless gateway for **OpenAI Codex and other Responses-compatible clients**:

- forwards `/responses` traffic to Chat Completions, Gemini Native, Anthropic Messages, Grok Web, and native Responses upstreams;
- preserves Codex-oriented protocol behavior around `previous_response_id`, tool-call replay, autocompact, and normalized error handling;
- ships a standalone wrapper CLI plus a separate MCP stdio entrypoint for `web_fetch` / `web_search`.

## Quick start

### Prepare config

The headless entrypoints read `~/.codex-app-transfer/config.json` by default.
The most important fields today are:

- `activeProvider`
- `gatewayApiKey`
- `providers[]`
- `settings.webFetchBackend`

See `crates/registry/src/schema.rs` for the canonical typed schema.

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

Current CI and doc validation are:

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --no-fail-fast
cargo run -p xtask --release -- gen-fixtures
git diff --exit-code -- tests/replay/fixtures/registry/
python3 scripts/check_acknowledgements.py
```

Useful focused checks while iterating:

```bash
cargo test -p codex-app-transfer-headless
cargo test -p codex-app-transfer-proxy
cargo test -p codex-app-transfer-adapters
```

`.githooks/pre-push` mirrors only the first three commands as a fast local
subset; fixture drift and acknowledgements-length checks remain CI gates.

## Release workflow

- `.github/workflows/release.yml` packages only the headless binary.
- Current artifacts: Linux, macOS arm64, macOS x64, and Windows x64.
- Every new tag must ship with a committed `release-notes/vX.Y.Z.md`.
- That rule is enforced in the release workflow by
  `scripts/check_release_notes_present.py`.
- GitHub Releases are published as drafts first.

## Maintenance notes

- `CHANGELOG.md` and `release-notes/` are historical release records, not the
  primary source of truth for how the current repo works.
- Older entries still mention GUI/Tauri/desktop behavior because that was the
  shipped product at the time, not because the current mainline still contains it.
- `litellm/` remains a reference-only directory and must not be modified or removed directly.
- `tools/superpowers/` is vendored upstream content; see its `VENDOR.md` before refreshing it.
- `feedback-worker/` is an optional Cloudflare Worker subproject, not part of
  the current headless binary runtime path or CI gate.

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
