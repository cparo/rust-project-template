---
title: Onboarding 04: Choose the supported platforms, MSRV and toolchain pin
labels: onboarding, ready-for-human
blocked_by: 02-product-brief
---

## Goal

Turn the product brief's "What will they run it on?" into build targets: what CI builds and
tests on, which targets `cargo deny` audits, the minimum supported Rust version, and the pinned
development toolchain.

## What it owns

- `.github/workflows/ci.yml`: the OS matrix of the gate and MSRV jobs, and the MSRV.
- `deny.toml`: `targets`.
- `Cargo.toml`: `rust-version`.
- `CLAUDE.md` "Rust Edition and Toolchain": the MSRV and its reason.
- `rust-toolchain.toml`: the pinned toolchain.

## Questions

1. Which operating systems and processors must the product run on? Which can wait?
2. Which target triples should `cargo deny` audit? (Those it will ship for.)
3. What is the MSRV? 1.90 is the template's; raise it only for a feature or dependency that
   needs it, and say which.
4. Should the pinned toolchain move to the current stable now?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 04-platforms-toolchain` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- An ADR records the platforms and the MSRV.
