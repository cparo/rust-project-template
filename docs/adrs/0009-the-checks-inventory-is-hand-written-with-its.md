# ADR-0009 — The checks inventory is hand-written, with its paths link-checked

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2026-12-18
- **Issue:** —
- **Architecture:** [Safety and Quality Checks](../architecture/checks.md#safety-and-quality-checks)

## Context

An audit of the template found eleven mechanically enforced checks and about fifteen that run
only when the agent follows CLAUDE.md or a skill. That split was nowhere in the repository, so a
reader could not tell which rules a hook or CI guarantees and which depend on instructions being
followed.

## Decision

- `docs/architecture/checks.md` lists every check, with its location, its trigger and whether its
  result is deterministic. It is written by hand.
- Every location is a relative Markdown link, so the existing link check in
  `cargo xtask check` fails when a file it names is moved or deleted. No new checking code is
  added.

## Alternatives considered

- **Generate the inventory from the code** — the agent-followed checks live in prose, so they
  cannot be found mechanically, and a generator for only half the table would still need the
  other half written by hand.
- **Plain-text paths** — they go stale silently when a file moves.

## Consequences

- Adding or changing a check means updating the table by hand. Only a vanished path is caught;
  a wrong description or a missing row is not.
- Known gaps in enforcement when this was recorded:
  - CI blocks nothing until branch protection requires its jobs
    (`.github/onboarding/12-github-settings.md`, done by hand).
  - A human can skip the git hook with `--no-verify`. The commit guard constrains only the agent,
    and only for the command shapes it parses (not a script file, an alias or `eval`).
  - Nothing checks that a `Cargo.lock` change comes with an ADR. Of the agent-only rules, this is
    the one most easily enforced in CI.
  - `cargo test` and `cargo deny` are not in the commit gate. Only CI runs them.
  - `clippy::undocumented_unsafe_blocks` and `clippy::wildcard_imports` are not enabled, and no
    coverage tool is configured.
