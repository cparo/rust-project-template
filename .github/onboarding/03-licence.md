---
title: Onboarding 03: Confirm or change the project licence
labels: onboarding, ready-for-human
---

## Goal

The template is licensed `MIT OR Apache-2.0` and accepts only permissively licensed
dependencies (ADR-0001, `docs/adrs/0001-the-project-is-licensed-mit-or-apache-2-0-and.md`).
Confirm that, or choose another licence, and name the copyright holders.

## What it owns

- `LICENSE-MIT`: the copyright holders.
- `docs/architecture/licensing.md` "Project licence".
- If the licence changes: `Cargo.toml` `license`, the `LICENSE-*` files, the `deny.toml`
  allowlist, and the licence files `crates/xtask/src/notices.rs` reads (`OWN_LICENSES`).

## Questions

1. Who holds the copyright: a person, the project's contributors, an organisation?
2. Is `MIT OR Apache-2.0` right for this project? If not, which licence, and why?
3. If the licence changes, which dependency licences does it allow? Copyleft entries need a
   human decision (`flag-risk`, tag `license`).

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 03-licence` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- If the licence changed, a new ADR supersedes ADR-0001.
