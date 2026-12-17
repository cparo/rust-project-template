---
title: Onboarding 11: Seed the glossary (optional)
labels: onboarding, ready-for-human
blocked_by: 02-product-brief
---

## Goal

`GLOSSARY.md` holds the project's domain language, so code, docs and conversations use one word
for one thing. It is created lazily, so this issue is optional: close it if the domain's terms
are not yet settled.

## What it owns

- `GLOSSARY.md` (new), written with the `domain-modeling` skill.

## Questions

1. Which terms does the product brief use that a newcomer would misread?
2. Are there words the domain uses loosely that the project should pin down?
3. Are there two words for one thing that should become one?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 11-glossary` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- `GLOSSARY.md` exists, or the issue is closed as not needed yet.
