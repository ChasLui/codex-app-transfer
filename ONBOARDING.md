# Codex App Transfer — Headless Onboarding Runbook

> 这份 runbook 只覆盖 **当前仍存在** 的 headless 仓库形态。
> 历史桌面/Tauri 细节已退役；若你在 `CHANGELOG.md` 或旧 release notes 里看到 GUI 描述，请把它们当作历史记录而不是当前实现。

## 1. 先建立正确心智

当前仓库只保留三类东西：

1. **本地代理运行时**：把 Responses 请求转成目标上游协议。
2. **wrapper CLI**：`codex-app-transfer-headless`，负责起代理或起 MCP stdio 服务。
3. **MCP/技能资产**：headless web tools 与 vendored `tools/superpowers/` 技能树。

已删除：

- `frontend/`
- `src-tauri/`
- 托盘/窗口/UI 交互
- 桌面打包与 macOS entitlements 资源

## 2. 第一天怎么跑起来

### 2.1 prerequisites

- Rust stable（仓库当前锁定 `rust-version = 1.85`）
- 常规构建工具链（`cargo fmt` / `cargo test` 可用）

### 2.2 常用命令

```bash
# 跑完整质量门禁
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --no-fail-fast
cargo run -p xtask --release -- gen-fixtures
git diff --exit-code -- tests/replay/fixtures/registry/
python3 scripts/check_acknowledgements.py

# 起本地代理
cargo run -p codex-app-transfer-headless -- serve --host 127.0.0.1 --port 18080

# 起 MCP stdio 工具
cargo run -p codex-app-transfer-headless -- mcp serve-webfetch

# 出 release binary
make headless-bin

# 改 wrapper CLI / MCP 入口时的定向测试
cargo test -p codex-app-transfer-headless
```

### 2.3 默认路径

- 配置：`~/.codex-app-transfer/config.json`
- 会话/日志/工件：`~/.codex-app-transfer/`
- vendored 技能树：`tools/superpowers/`

## 3. 仓库地图

```text
crates/headless/            CLI 二进制入口
crates/proxy/               axum router / forwarding / diagnostics
crates/adapters/            协议转换与 compact/tool artifact 逻辑
crates/http/                fetch/search 与联网后端
crates/registry/            config schema / provider presets / healing
crates/codex_integration/   ~/.codex 相关读写/恢复
crates/usage_tracker/       rollout 用量聚合
xtask/                      仅保留 fixture 生成
tools/superpowers/          vendored superpowers skill/plugin 子树
```

## 4. 现在最重要的项目约束

- `litellm/` 只作参考，不可直接修改或删除。
- README 中英双文件必须与用户可见行为同 PR 更新。
- 仓库当前只接受 **headless** 方向改动；不要重新引入 GUI/Tauri 依赖或文档。
- `tools/superpowers/` 是 vendored 上游内容；更新时优先移动整棵子树，不要手改 skill 文本。

## 5. CI / release / worktree

### 5.1 CI

`.github/workflows/ci.yml` 当前完整跑：

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --no-fail-fast
cargo run -p xtask --release -- gen-fixtures
git diff --exit-code -- tests/replay/fixtures/registry/
python3 scripts/check_acknowledgements.py
```

`.githooks/pre-push` 是快速子集，只镜像前三步，不跑 `xtask --release` 与
README acknowledgements 长度检查。

### 5.2 release

`release.yml` 现在只产出 headless 二进制归档：

- Linux tar.gz
- macOS arm64 tar.gz
- macOS x64 tar.gz
- Windows zip

额外约束：

- 发版前必须先提交对应 `release-notes/vX.Y.Z.md`
- workflow 会用 `scripts/check_release_notes_present.py` 卡住缺失或空文件
- GitHub Release 先以 draft 形式发布

### 5.3 worktree 流程

继续遵守 `AGENTS.md`：

- 主仓 `main` 不直接开发
- feature 一律在 sibling worktree
- 同一对话的后续任务继续沿用当前 worktree / branch / PR
- 禁止自动 merge

### 5.4 文档面

当前最重要的文档面：

- `README.md` / `README.en.md`
- `ONBOARDING.md`
- `ARCHITECTURE_PROTOCOL_GUIDE.md`
- `release-notes/README.md`
- `feedback-worker/README.md`

如果某份文档出现 GUI / Tauri / frontend / provider 页面描述，先确认它是在
讲**历史发布记录**还是**当前主线行为**；只有前者允许保留。

## 6. 如何判断自己没有走偏

完成改动前至少自查以下问题：

- 我有没有重新引入任何 UI / GUI / Tauri 依赖？
- README / ONBOARDING 是否仍把项目描述成桌面应用？
- 历史 release notes / changelog 是否被清楚标成历史记录，而不是当前用法文档？
- 脚本、workflow、Makefile 是否还引用已删除的 GUI 路径？
- `cargo fmt` / `cargo check` / `cargo test` / `xtask gen-fixtures` /
  acknowledgements 检查是否都通过？
