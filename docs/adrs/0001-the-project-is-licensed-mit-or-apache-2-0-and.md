# ADR-0001 — The project is licensed MIT OR Apache-2.0 and accepts only permissively licensed dependencies

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-17
- **Issue:** —
- **Architecture:** [Project licence](../architecture/licensing.md#project-licence)

## Context

Adopted with the template. A project made from it may keep this decision or supersede it with a new record during onboarding.

The project's own licence decides which dependency licences are compatible, and CLAUDE.md's
dependency policy needs a concrete allowlist in `deny.toml` to enforce.

## Decision

The project is dual-licensed `MIT OR Apache-2.0`. `deny.toml` allows only permissive licences
(MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Zlib,
Unicode-3.0, CC0-1.0, BSL-1.0). Copyleft licences, weak copyleft included, are not allowed without
human review.

## Alternatives considered

- **MIT only** — simpler, but Apache-2.0 adds an explicit patent grant from contributors.
- **Apache-2.0 only** — incompatible with GPLv2-only downstream users; the dual licence is the Rust
  ecosystem convention and costs nothing.
- **GPL** — would allow copyleft dependencies but rule out permissive reuse of the code.

## Consequences

- Crates under MPL-2.0, LGPL or GPL are rejected by `cargo deny` until a human approves an
  exception, recorded in a new ADR.
- Onboarding issue `03-licence` confirms this choice or supersedes this record.
