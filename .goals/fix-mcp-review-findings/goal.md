# Goal: Fix MCP review findings

## User Request

Use the goal skill process.  
Additional context from the user: "修复,测试,验证继续"

## Refined Goal

Fix the two high-priority issues found by adversarial review in the headless
MCP/runtime path, then validate the fixes with focused automated coverage and
the repository's full current quality gates. The first issue is that adapter
compaction guidance still tells models to call `read_tool_artifact` even
though the headless MCP surface does not expose that tool. The second issue is
that the MCP stdio server processes requests in a blocking serial loop, which
can delay `ping` and other control traffic behind slow tool calls.

## Acceptance Criteria

- [ ] Criterion 1: The `read_tool_artifact` guidance mismatch is fixed so
      model instructions and the exposed MCP tool surface are consistent.
- [ ] Criterion 2: The MCP stdio path no longer blocks control traffic such as
      `ping` behind long-running tool calls in the problematic way identified
      by review.
- [ ] Criterion 3: Automated tests are added or updated to cover both
      regressions and prevent recurrence.
- [ ] Criterion 4: Full current validation and quality gates pass after the
      fix.

## Scope Boundaries

**In scope:**
- Fixing both adversarial-review findings.
- Small protocol/concurrency/testability refactors required to fix those
  findings safely.
- Adding regression tests and rerunning full validation.

**Out of scope:**
- Unrelated feature design or broader protocol redesign not required for the
  two fixes.
- Modifying or removing `litellm/`, which is reference-only by project rule.

## Applicable Project Conventions

**Quality gate command:**
- `cargo fmt --all -- --check`
- `cargo check --workspace --all-targets`
- `cargo test --workspace --no-fail-fast`
- `cargo run -p xtask --release -- gen-fixtures`
- `git diff --exit-code -- tests/replay/fixtures/registry/`
- `python3 scripts/check_acknowledgements.py`

**Commit convention:**
- Use conventional commit style with role markers (`[B]` / `[I]`).
- Use real git identity and no AI `Co-Authored-By` trailer.
- Assisted-by trailer required: `Assisted-by: Claude:Sonnet-4.6`

**Guidelines:**
- No files found under `.agents/guidelines/` or `.github/guidelines/`.

**Rules:**
- `AGENTS.md`: ask instead of guessing when context is uncertain.
- `AGENTS.md`: `litellm/` must not be modified or removed directly.
- `AGENTS.md`: continue on the same worktree/PR in this conversation; do not
  auto-merge.
- Verify before claiming done.
