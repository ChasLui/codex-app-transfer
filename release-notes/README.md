# Release notes index

`release-notes/vX.Y.Z.md` stores the committed body for each tagged release.

## How to read this directory

- These files are **historical release artifacts**, not the source of truth for
  the repo’s current shape.
- Older notes legitimately mention the desktop app, Tauri, embedded webviews,
  tray flows, or other removed surfaces because those were the shipped artifacts
  at the time.
- For the **current** headless-only repo, use:
  - `README.md`
  - `README.en.md`
  - `ONBOARDING.md`
  - `CHANGELOG.md` top banner

## Current release-process rule

The headless release workflow still requires a checked-in note file for every
new tag:

- filename: `release-notes/vX.Y.Z.md`
- enforced by: `scripts/check_release_notes_present.py`
- consumed by: `.github/workflows/release.yml`

So even though this directory is historical in content, it remains active in
the release pipeline.
