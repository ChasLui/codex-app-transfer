# Goal: Comprehensive headless testing

## User Request

Use the goal skill process.  
Additional context from the user: "全面测试以及完善补充测试用例"

## Refined Goal

Expand and strengthen the repository's automated test coverage for the
headless-only project. Focus first on the wrapper CLI, MCP skills, key Rust
core modules, and high-value regression paths introduced by the GUI removal.
The result must go beyond merely running existing tests: it should add missing
automated coverage where the current headless surfaces are under-tested while
keeping the repository green under its current quality gates.

## Acceptance Criteria

- [ ] Criterion 1: The repository's current automated validation flow passes,
      including the existing headless quality gates and relevant test suites.
- [ ] Criterion 2: Missing automated tests are added for the highest-priority
      headless surfaces, especially wrapper CLI, MCP skills, and key headless
      Rust logic.
- [ ] Criterion 3: The added tests cover meaningful regression scenarios
      rather than only shallow smoke checks.
- [ ] Criterion 4: Any small refactors introduced are limited to improving
      testability and do not expand into unrelated feature work.

## Scope Boundaries

**In scope:**
- Running and validating the current headless test flow.
- Adding or improving automated tests for wrapper CLI, MCP skills, and key
  Rust core behavior.
- Small targeted refactors only when required to make critical behavior
  testable.

**Out of scope:**
- Large feature changes unrelated to testing.
- Broad refactors not needed for testability.
- Modifying or removing `litellm/`, which is reference-only by project rule.

## Applicable Project Conventions

**Quality gate command:**
- `.github/workflows/ci.yml` and `.githooks/pre-push` currently enforce:
  - `cargo fmt --all -- --check`
  - `cargo check --workspace --all-targets`
  - `cargo test --workspace --no-fail-fast`
- Additional repo validation:
  - `cargo run -p xtask --release -- gen-fixtures`
  - `git diff --exit-code -- tests/replay/fixtures/registry/`
  - `python3 scripts/check_acknowledgements.py`

**Commit convention:**
- No AI `Co-Authored-By` trailer or AI author/committer email is allowed.
- Continue using the project worktree/PR flow; do not auto-merge.
- Goal-skill role markers remain required in title (`[B]` / `[I]`).
- Assisted-by trailer required: `Assisted-by: Claude:Sonnet-4.6`

**Guidelines:**
- No files found under `.agents/guidelines/` or `.github/guidelines/`.

**Rules:**
- `AGENTS.md`: ask instead of guessing when context is uncertain.
- `AGENTS.md`: `litellm/` must not be modified or removed directly.
- `AGENTS.md`: later tasks in this conversation stay on the same worktree/PR.
- Verify before claiming done.
