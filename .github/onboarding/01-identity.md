---
title: Onboarding 01: Name the project, describe it, and point it at its repository
labels: onboarding, ready-for-human
---

## Goal

Replace the template's stand-in name and repository with this project's own.

## What it owns

- `README.md`: the title and one-line description.
- `CLAUDE.md`: the title, and the repository slug under "Agent skills".
- `Cargo.toml`: `repository`.
- `docs/architecture/README.md`, `docs/product/README.md`, `docs/user/README.md`: the titles.
- `crates/xtask/src/project.rs`: `DISPLAY_NAME`, used in release artifact names and the licence
  notices.

## Questions

1. What is the product called, as users will see it?
2. In one line, what is it?
3. What is the GitHub repository (`owner/name`)?
4. Is the display name different from the crate names (for example `My Tool` and `my_tool`)?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 01-identity` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
