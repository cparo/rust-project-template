---
title: Onboarding 10: Plan, or remove, the user guide
labels: onboarding, ready-for-human
blocked_by: 02-product-brief
---

## Goal

`docs/user/` is a guide for the product's users, written with the `user-docs` skill. The skill
reads facts (ranges, defaults, labels) from the code, so it needs to know where they live.

## What it owns

- `docs/user/README.md`: who the guide is for, installing, getting started.
- `.claude/skills/user-docs/SKILL.md` step 1: where user-facing facts live in code.
- If removed: `docs/user/`, `.claude/skills/user-docs/`, and their mentions in CLAUDE.md,
  README.md and `crates/xtask/src/budget.rs`.

## Questions

1. Who reads the guide? Are they the product brief's users, or others too (administrators,
   integrators)?
2. Where in the code will user-facing facts live: settings and their defaults, commands,
   labels, messages?
3. Does the project need a guide in the repository at all, or does it document itself another
   way (`--help`, rustdoc for a library, a website)?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 10-user-guide` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
