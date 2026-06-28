# Goal: Comprehensive documentation refresh

## User Request

Use the goal skill process.  
Additional context from the user: "全面更新文档"

## Refined Goal

Refresh the repository documentation so it accurately reflects the current
headless-only project, its wrapper CLI and MCP skills, its current test and
validation workflow, and its collaboration/release expectations. The update
should cover the primary user-facing and contributor-facing documentation
surfaces in both Chinese and English where applicable, and remove or clearly
reframe stale GUI-era or outdated process descriptions.

## Acceptance Criteria

- [ ] Criterion 1: Primary project documents are aligned with the current
      headless-only repository structure, runtime model, and usage flow.
- [ ] Criterion 2: Chinese and English documentation are kept in sync for the
      major user-facing surfaces, especially `README.md` and `README.en.md`.
- [ ] Criterion 3: Documentation reflects the current validation/test/release
      process, including relevant quality gates and current repo workflows.
- [ ] Criterion 4: Obsolete or misleading GUI-era / old-process descriptions
      are removed, rewritten, or clearly marked as historical where needed.

## Scope Boundaries

**In scope:**
- Updating major user-facing and contributor-facing docs such as
  `README.md`, `README.en.md`, `ONBOARDING.md`, and other high-impact docs
  that are currently stale after the headless migration and recent test work.
- Adding command examples, directory explanations, and workflow descriptions
  needed for accuracy.
- Making documentation-only structural clarifications where needed.

**Out of scope:**
- Product or runtime behavior changes unrelated to documentation accuracy.
- Large non-documentation refactors.
- Modifying or removing `litellm/`, which is reference-only by project rule.

## Applicable Project Conventions

**Quality gate command:**
- Current CI/doc validation includes:
  - `cargo fmt --all -- --check`
  - `cargo check --workspace --all-targets`
  - `cargo test --workspace --no-fail-fast`
  - `cargo run -p xtask --release -- gen-fixtures`
  - `git diff --exit-code -- tests/replay/fixtures/registry/`
  - `python3 scripts/check_acknowledgements.py`

**Commit convention:**
- No AI `Co-Authored-By` trailer or AI author/committer email is allowed.
- Continue using the same worktree/PR; do not auto-merge.
- Goal-skill role markers remain required in title (`[B]` / `[I]`).
- Assisted-by trailer required: `Assisted-by: Claude:Sonnet-4.6`

**Guidelines:**
- No files found under `.agents/guidelines/` or `.github/guidelines/`.

**Rules:**
- `AGENTS.md`: `README.md` / `README.en.md` must be updated in the same PR
  for user-visible behavior changes.
- `AGENTS.md`: `litellm/` must not be modified or removed directly.
- `AGENTS.md`: stay on the same worktree/PR in this conversation.
- Verify before claiming done.
