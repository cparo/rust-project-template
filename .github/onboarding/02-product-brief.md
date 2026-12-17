---
title: Onboarding 02: Write the product brief: users, use cases, platforms and non-goals
labels: onboarding, ready-for-human
blocked_by: 01-identity
---

## Goal

Write `docs/product/README.md`: who the product is for, how they will use it, what it runs on,
and what it is not. Later decisions are tested against it, so it should be specific enough to
say no to things. Requirements are not listed here: they are found and recorded in GitHub
issues and ADRs as the work goes.

## What it owns

- `docs/product/README.md`: every section.

## Questions

1. Who is the first and primary user? What do they already know, and what are they trying to
   get done?
2. Who is it explicitly *not* for?
3. What is the smallest version that user would find useful?
4. Which capabilities widen it after that, in what order?
5. What will they run it on: which operating systems, devices, environments?
6. What might a reader expect it to do that it never will, and why not?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 02-product-brief` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
