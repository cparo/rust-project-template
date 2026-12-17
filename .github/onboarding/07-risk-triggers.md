---
title: Onboarding 07: Review when agents must stop and ask
labels: onboarding, ready-for-human
blocked_by: 06-domain-constraints
---

## Goal

CLAUDE.md "When to Stop and Ask a Human" lists the actions an agent must put to a human first,
each with a tag the `flag-risk` skill uses. Fit the list to this project.

## What it owns

- `CLAUDE.md` "When to Stop and Ask a Human".
- `.claude/skills/flag-risk/SKILL.md`: the tag list, kept in step.

## Questions

1. Which triggers fit this project as they are, and which do not apply?
2. What else here is risky enough to need a human first? (For example: anything touching
   money, medical data, a public API's compatibility, a hardware safety limit.)
3. What is the portability boundary: the platform crates, or something more specific?
4. Does any new trigger need a new tag?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 07-risk-triggers` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- An ADR records any trigger added or removed.
