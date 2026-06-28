# Codex App Transfer

> [!IMPORTANT]
> 本仓库现已彻底切换为 **headless-only**：只保留本地代理运行时、wrapper CLI 与 MCP 工具入口。
> `frontend/`、`src-tauri/`、桌面托盘/窗口与相关打包资源均已删除。

<p align="center">
  <a href="README.md">简体中文</a> |
  <a href="README.en.md">English</a> |
  <a href="CHANGELOG.md">Changelog</a> |
  <a href="release-notes/README.md">Release notes</a> |
  <a href="https://cmochance.github.io/codex-app-transfer/">Code Graph</a>
</p>

## 项目是什么

Codex App Transfer 是一个面向 **OpenAI Codex / Responses 兼容客户端** 的本地 headless 网关：

- 把 `/responses` 请求转发到 Chat Completions、Gemini Native、Anthropic Messages、Grok Web 与原生 Responses 上游。
- 通过 `previous_response_id`、工具调用回放、autocompact 与错误归一化，尽量保持 Codex 期望的协议行为。
- 提供一个独立的 wrapper CLI，以及一个可单独运行的 MCP stdio 工具入口（`web_fetch` / `web_search`）。

## 快速开始

### 先准备配置

headless 入口默认读取 `~/.codex-app-transfer/config.json`。当前最关键的字段是：

- `activeProvider`
- `gatewayApiKey`
- `providers[]`
- `settings.webFetchBackend`

规范字段定义以 `crates/registry/src/schema.rs` 为准。

### 运行 headless 代理

```bash
cargo run -p codex-app-transfer-headless -- serve --host 127.0.0.1 --port 18080
```

默认配置文件位置：

- `~/.codex-app-transfer/config.json`
- 会话/工件等持久化数据仍落在 `~/.codex-app-transfer/`

### 运行 MCP stdio 工具

```bash
cargo run -p codex-app-transfer-headless -- mcp serve-webfetch
```

当前暴露的 MCP 工具：

- `web_fetch`
- `web_search`

### 构建发布二进制

```bash
make headless-bin
```

产物：

```text
target/release/codex-app-transfer-headless
```

## 现在保留的核心能力

- **本地代理/协议转换**：Responses ↔ chat/gemini/anthropic/grok/native passthrough
- **Provider 映射**：把 OpenAI 风格模型名映射到真实上游模型
- **上下文处理**：历史回放、compact、工具输出裁剪/工件化、重试语义归一
- **Headless web tooling**：通过独立 MCP 入口提供 `web_fetch` / `web_search`
- **Vendored skills**：保留 `tools/superpowers/`，用于维护随仓分发的技能树

## 仓库地图

```text
crates/headless/            wrapper CLI + MCP stdio 入口
crates/proxy/               axum 代理、路由、转发
crates/adapters/            协议转换核心
crates/registry/            config schema / provider presets / healing
crates/http/                联网与抓取后端
crates/codex_integration/   ~/.codex 相关集成与恢复逻辑
crates/usage_tracker/       rollout 用量聚合
tools/superpowers/          vendored superpowers skill/plugin 树
xtask/                      fixture 生成
```

## 质量门禁

本仓库当前的 CI / 文档校验是：

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --no-fail-fast
cargo run -p xtask --release -- gen-fixtures
git diff --exit-code -- tests/replay/fixtures/registry/
python3 scripts/check_acknowledgements.py
```

常用定向验证：

```bash
cargo test -p codex-app-transfer-headless
cargo test -p codex-app-transfer-proxy
cargo test -p codex-app-transfer-adapters
```

`.githooks/pre-push` 只镜像前三步，作为本地快速子集；fixture 回归与
acknowledgements 长度检查仍以 CI 为准。

## 发版流程

- `.github/workflows/release.yml` 现在只打包 headless 二进制。
- 当前产物：Linux、macOS arm64、macOS x64、Windows x64。
- 每个新 tag 都必须随仓提交 `release-notes/vX.Y.Z.md`。
- 该约束由 `scripts/check_release_notes_present.py` 在 release workflow 中强制校验。
- GitHub Release 先以 draft 形式发布。

## 维护说明

- `CHANGELOG.md` / `release-notes/` 是历史发布记录，不再承担“当前仓库怎么用”的说明职责。
- 历史条目仍会提到 GUI / Tauri / 桌面能力；那是当时已发布内容，不代表当前主线。
- `litellm/` 仍是参考目录，按仓库规则不可直接修改或删除。
- `tools/superpowers/` 为 vendored 上游内容，更新时请看其 `VENDOR.md`。
- `feedback-worker/` 是可选 Cloudflare Worker 子项目，不属于当前 headless 二进制运行路径或 CI 门禁。

## 致谢

- [`farion1231/cc-switch`](https://github.com/farion1231/cc-switch) — provider 切换启发
- [`BerriAI/litellm`](https://github.com/BerriAI/litellm) — 协议转换思路
- [`openai/codex`](https://github.com/openai/codex) — compact prompt 骨架
- [`Piebald-AI/claude-code-system-prompts`](https://github.com/Piebald-AI/claude-code-system-prompts) — prompt 锚点
- [`7as0nch/mimo2codex`](https://github.com/7as0nch/mimo2codex) — SSE 行为借鉴
- [`router-for-me/CLIProxyAPI`](https://github.com/router-for-me/CLIProxyAPI) — Gemini OAuth wire
- [`obra/superpowers`](https://github.com/obra/superpowers) — vendored 技能树
- [`ryoppippi/ccusage`](https://github.com/ryoppippi/ccusage) — 用量解析

完整借鉴清单、license 与 file:line 索引见 [`ACKNOWLEDGEMENTS.md`](ACKNOWLEDGEMENTS.md)。
