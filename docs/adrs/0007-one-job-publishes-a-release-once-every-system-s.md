# ADR-0007 — One job publishes a release once every system's build passes

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-17
- **Issue:** —
- **Architecture:** [Publishing](../architecture/releases.md#publishing)

## Context

Adopted with the template. A project made from it may keep this decision or supersede it with a new record during onboarding.

A release is built on several systems. If each system's job published its own zip, a failure in
one would leave half a release, and every job would run project code with the right to write.

## Decision

- A first job checks the tag against the workspace version and the notes file
  `docs/releases/<tag>.md`, which must exist and contain no `TO BE FILLED IN`.
- A job per system runs the tests, builds the zip with `cargo xtask dist --zip` and hands it on.
  These jobs can only read.
- One publish job needs them all. It alone has `contents: write`, checks out nothing, and creates
  the GitHub Release with every zip and the notes.
- Files pass between the jobs through GitHub's own `upload-artifact` and `download-artifact`,
  pinned to full commit SHAs ([ADR-0004](0004-github-actions-are-pinned-to-commit-shas-and.md)).

## Alternatives considered

- **Each system's job adding its zip to a release** — whoever comes first publishes a release
  without the others'.
- **A draft release completed by hand** — a step to forget.
- **Publishing locally with `gh release`** — depends on the releaser's machine, and nothing ensures
  tests ran or the version matched.

## Consequences

- A test that fails on one system stops the release for all.
- The workflow runs only on a tag, so it cannot be tried before the first release that uses it.
