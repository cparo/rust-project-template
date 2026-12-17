# ADR-0006 — Release licence notices are generated in xtask

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-17
- **Issue:** —
- **Architecture:** [Licence notices](../architecture/releases.md#licence-notices)

## Context

Adopted with the template. A project made from it may keep this decision or supersede it with a new record during onboarding.

Most permissive licences (MIT, Apache-2.0, Zlib) require their text and copyright notice to travel
with binaries, so a release must carry notices that are complete and track `Cargo.lock`. Many
published crates have no licence file in their package, though each declares an SPDX expression in
its manifest.

## Decision

- `cargo xtask dist` writes `THIRD-PARTY-NOTICES.txt` from `cargo metadata` for the release
  target: every crate reached from the binary crate along normal dependency edges, with its
  licence files copied verbatim. A crate that ships none gets the standard text of a licence its
  expression offers (MIT, its copyright line naming the crate's authors, else Apache-2.0, else
  BSL-1.0); a crate with neither fails the build unless an override in `project.rs` says why it
  needs no text. The project's own licence files go beside it.
- Every crate inherits one workspace version, which the release carries.

## Alternatives considered

- **cargo-about** — the established tool, but it is a dependency to install and configure (its
  own licence allowlist duplicating `deny.toml`), and xtask already parses `cargo metadata`.
- **An override per crate with no licence file** — a hand-kept list that silently goes stale. The
  standard-text fallback is what cargo-about does.

## Consequences

- A new dependency whose expression offers none of MIT, Apache-2.0 or BSL-1.0 and ships no licence
  file stops the release until someone reviews it.
- Proc-macro crates are listed although they generate code rather than link; that errs towards
  completeness.
