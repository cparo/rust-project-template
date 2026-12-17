---
title: Onboarding 13: Retire onboarding
labels: onboarding, ready-for-human
blocked_by: 01-identity, 02-product-brief, 03-licence, 04-platforms-toolchain, 05-crate-layout, 06-domain-constraints, 07-risk-triggers, 08-patent-research, 09-release-pipeline, 10-user-guide, 11-glossary, 12-github-settings
---

## Goal

With every other onboarding issue closed, remove the onboarding machinery. From then on
`cargo xtask check` fails on any onboarding marker left anywhere.

## What it owns

- Delete `.github/onboarding/`.
- Delete `.claude/skills/onboarding/`, and its mention in CLAUDE.md "Project Skills".
- Delete `crates/xtask/src/onboard.rs`, the `onboard` command in `crates/xtask/src/main.rs`,
  and its line in CLAUDE.md's commands and `docs/architecture/tooling.md` "Onboarding issues".
- `README.md`: replace "Starting a project from this template" with what a new contributor
  needs.
- Keep `cargo xtask onboarding-status` and the marker check: they now guard against leftovers.

## Questions

1. Is every other onboarding issue closed?
2. Does `cargo xtask onboarding-status` report nothing left?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 13-retire-onboarding` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- `.github/onboarding/` is gone, and `cargo xtask check` passes with no markers anywhere.
