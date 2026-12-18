# ADR-0008 — Pull request descriptions must name xtask and existing-test changes

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2026-12-18
- **Issue:** —
- **Architecture:** [Pull request checks](../architecture/tooling.md#pull-request-checks)

## Context

Two kinds of change could weaken the project's checks without anyone noticing. `crates/xtask` is
the commit gate itself, so a change there can loosen what every later commit is held to. Editing
or deleting an existing test is the easiest way to make a failing gate pass. Both arrived in pull
requests that looked like any other, and nothing in CI pointed a reviewer at them.

The rule needs the pull request description, which any pull request author writes. Reading it in
CI handles untrusted input in a new place (CLAUDE.md "When to Stop and Ask a Human", `security`).
The developer approved that trade-off together with the mitigations below.

## Decision

- The description names each changed xtask file under `## xtask changes` and each existing test
  file whose test code changed under `## Test changes`, as
  [Pull request checks](../architecture/tooling.md#pull-request-checks) defines.
- Test changes are detected per line. In a `.rs` file, a hunk counts when its *old* range is at
  or below the base version's first `#[cfg(test)]` line. Pure insertions, meaning new tests, do
  not count. Files in a `tests/` directory count when modified, deleted or renamed.
- `cargo xtask pr-check` enforces the rule, built on the in-house JSON parser, so no dependency
  is added ([ADR-0002](0002-repository-tasks-are-built-in-house-on-std-and.md)).
- It runs in its own workflow, `pr-description.yml`, on the `pull_request` event, including
  `edited`, with `contents: read`. It reads the description from `$GITHUB_EVENT_PATH` and only
  searches it for headings and paths. The description is never interpolated through
  `${{ github.event.pull_request.body }}`, and `pull_request_target` is not used.

## Alternatives considered

- **A checkbox ("I changed tests")** — it is one click to tick, and it says nothing about which
  files a reviewer should read.
- **Only require the heading** — an empty section would pass, so it would not point at anything.
- **File-level test detection (any change to a file with tests)** — nearly every source file has
  a test module, so almost every pull request would need the section and it would become noise.
- **Run on `pull_request_target`** — this gives the job a write token and secrets while it
  processes the author's text, and buys nothing for a read-only check.
- **Add the job to `ci.yml`** — `edited` events would then rebuild the whole matrix every time
  the description changes.

## Consequences

- Authors, agents included, write the two sections when they apply. `cargo xtask pr-check
  --base main --body-file <file>` checks a draft before `gh pr create`.
- The check proves a path is *named*, not that the change was justified. Review still decides.
- Tests written outside the `#[cfg(test)]` module or a `tests/` directory (doc tests, a test
  module in its own file) are not detected.
- Branch protection must list the new job as required, or it only warns
  (`.github/onboarding/12-github-settings.md`).
