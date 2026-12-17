---
title: Onboarding 09: Set up, or remove, the release pipeline
labels: onboarding, ready-for-human
blocked_by: 05-crate-layout
---

## Goal

The template releases a zip per system from a `vX.Y.Z` tag: `cargo xtask dist --zip` builds the
binary crate and its licence notices, and `.github/workflows/release.yml` publishes them all
once every system's build passes. Fit it to the product, or remove it if the project ships
some other way (a library on crates.io, a service).

## What it owns

- `crates/xtask/src/project.rs`: `BINARY_CRATE` and `RELEASE_TARGETS`.
- `.github/workflows/release.yml`: the build matrix and `SYSTEMS`.
- `docs/architecture/releases.md`: what a release holds, and any signing.
- `README.md` "Building and Running": how to run the product.
- If removed: `release.yml`, `crates/xtask/src/dist.rs` and `notices.rs` (keeping `version`),
  `docs/architecture/releases.md` and `docs/releases/`, and the mentions of them.

## Questions

1. How do users get the product: a downloaded zip, a package manager, crates.io, a container?
2. Which binary crate ships, and for which systems and processors?
3. Does a release need more than the executable and the licence notices (assets, an installer,
   an app bundle)? Does it need signing or notarization?
4. Should the release workflow be tried on a pre-release tag before the first real release?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 09-release-pipeline` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- An ADR records the release shape, or the removal.
