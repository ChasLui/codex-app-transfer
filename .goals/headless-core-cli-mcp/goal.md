# Goal: Remove UI/GUI and keep headless core

## User Request

Use the goal skill process.  
Additional context: "剥离所有 ui 和 gui, 本库核心目标只做 handless, 提供 wrapper cli mcp skills"

## Refined Goal

Refactor the repository so it no longer includes or depends on UI/GUI
surfaces, and make the project's core purpose purely headless. The final
deliverable must provide and preserve two usable execution surfaces:
wrapper CLI and MCP skills. The resulting build and runtime path must not
produce GUI artifacts or require GUI components.

## Acceptance Criteria

- [ ] Criterion 1: The repository builds and runs in a headless mode where
      no UI/GUI module is required for startup or core operation.
- [ ] Criterion 2: Wrapper CLI remains available and functional as a
      supported execution entrypoint.
- [ ] Criterion 3: MCP skills remain available and functional as a
      supported execution entrypoint.
- [ ] Criterion 4: Build/release flow no longer produces or depends on GUI
      targets/artifacts.

## Scope Boundaries

**In scope:**
- Removing UI/GUI codepaths, dependencies, scripts, and configs required to
  make the project headless-only.
- Keeping/adjusting related scripts and docs so the headless target, wrapper
  CLI, and MCP skills are coherent.

**Out of scope:**
- Unrelated feature development or broad refactors not required for
  headless migration.
- New capabilities beyond preserving wrapper CLI and MCP skills.

## Applicable Project Conventions

**Quality gate command:**
- `cargo fmt --all -- --check`
- `cargo check --workspace --exclude codex-app-transfer`
- `cargo test --workspace --exclude codex-app-transfer`

**Commit convention:**
- Use conventional commit style with project constraints from ONBOARDING.md:
  real git user identity; no AI Co-Authored-By trailer.
- Goal-skill role markers remain required in title (`[B]` / `[I]`).
- Assisted-by trailer required: `Assisted-by: Claude:Sonnet-4.6`

**Guidelines:**
- No files found under `.agents/guidelines/` or `.github/guidelines/`.

**Rules:**
- `AGENTS.md`: `litellm/` must not be modified or removed directly.
- `AGENTS.md`: no auto-merge; follow PR lifecycle constraints.
- `ONBOARDING.md`: do not commit on `main`; work via worktree/PR flow.
