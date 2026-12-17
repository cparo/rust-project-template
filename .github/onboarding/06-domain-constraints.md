---
title: Onboarding 06: State the domain constraints and the build-by-default core
labels: onboarding, ready-for-human
blocked_by: 02-product-brief
---

## Goal

Every project has rules particular to its domain that every change must respect: limits on a
hot path, data that must never leave the device, precision, accessibility. Write them into
CLAUDE.md, where agents read them on every task, and decide which code the project builds itself
rather than buying.

## What it owns

- `CLAUDE.md` "Domain Constraints".
- `CLAUDE.md` "Dependency Policy": the build-by-default core.

## Questions

1. What must every change in this domain respect, that a competent Rust developer new to the
   domain would get wrong?
2. How will tests enforce each rule? (A guard, a lint, a property test, a CI job.)
3. Which code must the project own outright: where correctness, performance or exposure is too
   important to leave to a dependency? Or does everything default to buy?
4. Are there none? Then the section is deleted, and that is the answer.

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 06-domain-constraints` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- An ADR records each constraint that was a real choice, and the build-by-default area.
