# Goal: Delete all remaining UI/GUI code

## User Request

Use the goal skill process.  
Additional context from the user:
"继续推进指导彻底剥离删除所有 ui 和 gui 代码变成 handless"

## Refined Goal

Remove all remaining UI and GUI code from the repository so the project is
fully headless in both code structure and documented purpose. This includes
deleting the frontend application, the Tauri desktop shell, GUI-specific
resources, and scripts or workflows that still depend on those surfaces. The
repository must remain centered on the headless runtime, wrapper CLI, and MCP
skills only.

## Acceptance Criteria

- [ ] Criterion 1: The repository no longer contains `frontend/`,
      `src-tauri/`, or other GUI-only source trees/resources required for the
      desktop application.
- [ ] Criterion 2: Build, release, and helper scripts no longer reference GUI
      or Tauri targets, and only support headless, CLI, or MCP flows.
- [ ] Criterion 3: README and related project docs no longer describe the
      project as a desktop app or GUI workflow; they describe only headless,
      wrapper CLI, and MCP usage.
- [ ] Criterion 4: The remaining repository still builds and passes the
      project's headless quality gates.

## Scope Boundaries

**In scope:**
- Deleting remaining GUI/UI directories and assets, including `frontend/`,
  `src-tauri/`, and directly related resources such as Tauri/macOS desktop
  packaging artifacts.
- Updating workflows, scripts, and docs that still mention or depend on GUI
  surfaces.
- Keeping headless runtime, wrapper CLI, and MCP skills coherent after the
  deletion.

**Out of scope:**
- Unrelated feature work or broad refactors beyond what is required to remove
  UI/GUI completely.
- Modifying or removing `litellm/`, which is reference-only by project rule.

## Applicable Project Conventions

**Quality gate command:**
- `.githooks/pre-push` runs:
  - `cargo fmt --all -- --check`
  - `cargo check --workspace --all-targets --exclude codex-app-transfer`
  - `cargo test --workspace --no-fail-fast --exclude codex-app-transfer`

**Commit convention:**
- Use project constraints from `ONBOARDING.md`: real git identity and no AI
  `Co-Authored-By` trailer.
- PR title should stay short and PR body should include `## Summary` and
  `## Test plan`.
- Goal-skill role markers remain required in title (`[B]` / `[I]`).
- Assisted-by trailer required: `Assisted-by: Claude:Sonnet-4.6`

**Guidelines:**
- No files found under `.agents/guidelines/` or `.github/guidelines/`.

**Rules:**
- `AGENTS.md`: ask instead of guessing when scope/history is uncertain.
- `AGENTS.md`: `litellm/` must not be modified or removed directly.
- `AGENTS.md`: continue on the same worktree/PR in this conversation; do not
  auto-merge.
- `ONBOARDING.md`: no AI co-author trailer in commit history.
