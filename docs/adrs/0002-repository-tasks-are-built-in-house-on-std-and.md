# ADR-0002 — Repository tasks are built in-house on std and anyhow

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-17
- **Issue:** —
- **Architecture:** [Repository tasks (xtask)](../architecture/tooling.md#repository-tasks-xtask)

## Context

Adopted with the template. A project made from it may keep this decision or supersede it with a new record during onboarding.

CLAUDE.md requires repository tasks (`check`, `new-adr`, `precommit`, `install-hooks`,
`generate-architecture-index`, `onboard`, `dist`) and makes every dependency a buy/build choice.
Tooling defaults to **buy**, so building needs a stated reason.

## Decision

`crates/xtask` is built on the standard library plus `anyhow` (pre-approved for binaries). Argument
parsing, directory walking, Markdown heading and link parsing, JSON parsing of `cargo metadata` and
`gh` output, and temp directories for tests are written in-house.

## Alternatives considered

- **`clap`** for arguments — a few commands with a handful of flags do not need it, and it brings
  a dependency tree that would need its own review.
- **`pulldown-cmark`** for Markdown — the checks only need ATX headings, fenced code blocks and
  inline links; a ~200-line parser covers that and is unit tested.
- **`serde_json`** — the tasks read a few fields of trusted JSON; a ~300-line parser covers it.
- **`walkdir`, `tempfile`, `regex`** — each replaced by a few dozen lines of std code.

## Consequences

- No buy/build decisions or licence reviews for tooling; `Cargo.lock` holds only `anyhow`.
- The Markdown parser handles a subset of CommonMark (no setext headings, no reference links). If
  the docs come to need more, buying `pulldown-cmark` is the next step, recorded in a new ADR.
