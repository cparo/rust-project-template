# Architectural Decision Records

This directory records **why** a concrete architectural decision was made: the alternatives
considered, the trade-offs accepted, and the findings that forced a choice. It complements, and is
deliberately separate from, the [architectural specs](../architecture/README.md) which answer
**how** the system is built and link back to these ADRs rather than restating their reasoning.

## Conventions

- **One file per decision**, at `NNNN-slug.md`, numbered zero-padded and monotonically increasing.
  Numbers are **never reused**. New records append to the end of the sequence regardless of which
  architecture section they support.
- Start new records with `cargo xtask new-adr "<decision>" --decided-by <value>`, which fills
  [`0000-template.md`](0000-template.md), takes the next number, and adds the index row.
- **Decided by** is the name of the person who decided, `agent, ratified by <who>`,
  or `agent, unratified`: so it is clear who signed off on each decision.
  `cargo xtask new-adr --decided-by human` fills in the name from `git config user.name`.
- **Status** is `Accepted` or `Superseded by ADR-NNNN`. A record is never deleted or edited to
  reverse its own decision — write a new record and mark the old one superseded.
- Link related records with `[ADR-NNNN](NNNN-slug.md)`; link back to the section under
  [`docs/architecture/`](../architecture/README.md) that the decision supports.

## Index

| ADR | Title | Status | Architecture section |
|---|---|---|---|
| [ADR-0001](0001-the-project-is-licensed-mit-or-apache-2-0-and.md) | The project is licensed MIT OR Apache-2.0 and accepts only permissively licensed dependencies | Accepted | [Project licence](../architecture/licensing.md#project-licence) |
| [ADR-0002](0002-repository-tasks-are-built-in-house-on-std-and.md) | Repository tasks are built in-house on std and anyhow | Accepted | [Repository tasks (xtask)](../architecture/tooling.md#repository-tasks-xtask) |
| [ADR-0003](0003-the-commit-guard-parses-shell-commands-with-python.md) | The commit guard parses shell commands with Python's standard library | Accepted | [Commit gate](../architecture/tooling.md#commit-gate) |
| [ADR-0004](0004-github-actions-are-pinned-to-commit-shas-and.md) | GitHub Actions are pinned to commit SHAs and updated by Dependabot | Accepted | [Continuous integration](../architecture/tooling.md#continuous-integration) |
| [ADR-0005](0005-expired-or-royalty-free-patents-may-be-implemented.md) | Expired or royalty-free patents may be implemented; others need a licensing SDK or review | Accepted | [Patent policy](../architecture/patents.md#patent-policy) |
| [ADR-0006](0006-release-licence-notices-are-generated-in-xtask.md) | Release licence notices are generated in xtask | Accepted | [Licence notices](../architecture/releases.md#licence-notices) |
| [ADR-0007](0007-one-job-publishes-a-release-once-every-system-s.md) | One job publishes a release once every system's build passes | Accepted | [Publishing](../architecture/releases.md#publishing) |
| [ADR-0008](0008-pull-request-descriptions-must-name-xtask-and.md) | Pull request descriptions must name xtask and existing-test changes | Accepted | [Pull request checks](../architecture/tooling.md#pull-request-checks) |
| [ADR-0009](0009-the-checks-inventory-is-hand-written-with-its.md) | The checks inventory is hand-written, with its paths link-checked | Accepted | [Safety and Quality Checks](../architecture/checks.md#safety-and-quality-checks) |
| [ADR-0010](0010-the-agent-reads-patent-status-from-google-patents.md) | The agent reads patent status from Google Patents and a human checks only when that fails | Accepted | [Patent policy](../architecture/patents.md#patent-policy) |
| [ADR-0011](0011-agent-instructions-do-not-repeat-what-mechanical.md) | Agent instructions do not repeat what mechanical checks enforce | Accepted | [Instructions that overlap a check](../architecture/checks.md#instructions-that-overlap-a-check) |
| [ADR-0012](0012-coding-agents-open-a-pull-request-when-done-and-a.md) | Coding agents open a pull request when done and a person merges it | Accepted | [Agent pull requests](../architecture/tooling.md#agent-pull-requests) |
| [ADR-0013](0013-a-request-that-names-a-gated-action-is-its.md) | A request that names a gated action is its approval | Accepted | [Agent approval gates](../architecture/tooling.md#agent-approval-gates) |
