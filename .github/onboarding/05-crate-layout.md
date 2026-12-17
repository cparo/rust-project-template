---
title: Onboarding 05: Lay out the first crates and their tiers
labels: onboarding, ready-for-human
blocked_by: 04-platforms-toolchain
---

## Goal

Split the workspace into its first crates, each with a kind from
`docs/architecture/crates.md`: core, I/O, platform, UI, binary, test support or tooling.
`cargo xtask check` enforces the tiers from the table in `crates/xtask/src/project.rs`.

## What it owns

- `docs/architecture/crates.md`: the crate map rows and any extra dependency rules.
- `crates/xtask/src/project.rs`: `CRATES`, `PLATFORMS`, `UNSAFE_ALLOWED`, `SCOPED_UNSAFE`.
- New crates under `crates/`, each with `version.workspace = true`, `edition.workspace = true`,
  `rust-version.workspace = true`, `license.workspace = true`, `[lints] workspace = true` and
  `#![forbid(unsafe_code)]` in its root.

## Questions

1. Which subsystems does the first version need? Which become crates now, and which wait?
2. What kind is each crate? Is there a binary crate yet, and what is it called?
3. Is any code platform-, device- or vendor-specific? Which platform crates hold it, and which
   third-party bindings may only they use?
4. Does any crate need `unsafe` code? Where, exactly, and why is there no safe alternative?
   (CLAUDE.md asks for a human decision before writing `unsafe`.)
5. Does any crate need a rule beyond the generic ones (for example, only one crate may depend
   on a serialization library)?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 05-crate-layout` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- An ADR records the split, and one each for any `unsafe` allowance.
