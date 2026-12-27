# Safety and Quality Checks

Every check the project relies on, with where it lives, what triggers it, and whether its result
is deterministic. A change that adds, removes or moves a check updates this file. Each "Where"
is a link, so `cargo xtask check` fails when its target disappears
([ADR-0009](../adrs/0009-the-checks-inventory-is-hand-written-with-its.md)).

Triggers: **Harness** is a Claude Code hook, run on the agent's tool calls. **Git hook** is the
local `pre-commit` hook. **CI** is GitHub Actions. **Agent** means it runs only if the agent
follows CLAUDE.md or a skill. Deterministic: **Yes**; **Yes\*** means the code is
deterministic but an input changes over time (runner images, the advisory database); **No**.

## Mechanical checks

| Check | Where | Trigger | Deterministic |
|---|---|---|---|
| Commit guard: blocks `git commit` until the git hook is installed, and blocks `--no-verify`, `-n` and `core.hooksPath` redirection | [settings](../../.claude/settings.json), [guard](../../.claude/hooks/guard_git_commit.py) | Harness, before every agent Bash call | Yes |
| Commit gate: `cargo xtask check`, then `cargo fmt --check`, then clippy with `-D warnings` | [main.rs](../../crates/xtask/src/main.rs), installed by [hooks.rs](../../crates/xtask/src/hooks.rs) | Git hook, once installed; CI | Yes |
| Line budget per kind of document | [budget.rs](../../crates/xtask/src/budget.rs) | Commit gate | Yes |
| Architecture heading citations and relative Markdown links resolve | [citations.rs](../../crates/xtask/src/citations.rs) | Commit gate | Yes |
| ADR fields filled and index matches the files | [adr.rs](../../crates/xtask/src/adr.rs) | Commit gate | Yes |
| Architecture table of contents is current | [arch_index.rs](../../crates/xtask/src/arch_index.rs) | Commit gate | Yes |
| Onboarding markers name an open onboarding issue | [onboarding.rs](../../crates/xtask/src/onboarding.rs) | Commit gate | Yes |
| Crate tiers, dependency rules and where `unsafe` may be | [crate_rules.rs](../../crates/xtask/src/crate_rules.rs), [project.rs](../../crates/xtask/src/project.rs) | Commit gate | Yes |
| Workspace lints `missing_docs`, `clippy::unwrap_used`, `clippy::expect_used` | [Cargo.toml](../../Cargo.toml) | Commit gate (as errors); any build | Yes |
| Gate, tests and the guard's `--self-test` on every system | [ci.yml](../../.github/workflows/ci.yml) `gate` | CI on push to `main` and pull requests | Yes\* |
| Build and tests on the MSRV | [ci.yml](../../.github/workflows/ci.yml) `msrv` | CI on push to `main` and pull requests | Yes |
| Licence allowlist, advisories, yanked crates, wildcard versions, sources | [deny.toml](../../deny.toml), [ci.yml](../../.github/workflows/ci.yml) `deny` | CI on push to `main` and pull requests | Yes\* |
| Description names changed xtask files and modified or removed existing tests | [pr_check.rs](../../crates/xtask/src/pr_check.rs), [pr-description.yml](../../.github/workflows/pr-description.yml); [rule](tooling.md#pull-request-checks) | CI on every pull request event, including edits | Yes |
| Release: tag matches the version, notes exist and are filled in, tests per system, every archive present | [release.yml](../../.github/workflows/release.yml) | CI on a `v*` tag | Yes |
| Actions pinned to commit SHAs; read-only token by default | [workflows](../../.github/workflows/ci.yml), [ADR-0004](../adrs/0004-github-actions-are-pinned-to-commit-shas-and.md) | Every workflow run | Yes |
| Action pin updates proposed (Cargo excluded) | [dependabot.yml](../../.github/dependabot.yml) | Weekly schedule; blocks nothing | Yes\* |
| Pinned toolchain with rustfmt and clippy | [rust-toolchain.toml](../../rust-toolchain.toml) | Every cargo call | Yes |
| LF line endings | [.gitattributes](../../.gitattributes) | Git checkout | Yes |
| Third-party licence notices in each release | [notices.rs](../../crates/xtask/src/notices.rs) | `cargo xtask dist`, in CI on a tag | Yes |

## Agent-followed checks

Each of these runs only when the agent follows the instruction. "Backstop" names the mechanical
check that catches part of it, if any.

| Check | Where | Trigger | Deterministic | Backstop |
|---|---|---|---|---|
| Stop and ask before a risky change the developer has not already named (third-party crate, patent, security, personal data, platform boundary, persisted format, messaging people, release, shared settings); [rule](tooling.md#agent-approval-gates) | [CLAUDE.md](../../CLAUDE.md#when-to-stop-and-ask-a-human), [flag-risk](../../.claude/skills/flag-risk/SKILL.md) | Agent | No | Licences and sources (`deny`); platform boundary (crate rules) |
| Buy/build decision and an ADR for every third-party crate added, upgraded or replaced, except those pre-approved | [CLAUDE.md](../../CLAUDE.md#dependency-policy), [new-adr](../../.claude/skills/new-adr/SKILL.md) | Agent | No | None |
| Exact pins for binaries, caret for libraries | [CLAUDE.md](../../CLAUDE.md#dependency-policy) | Agent | No | Wildcards only (`deny`) |
| Design decisions that constrain later work or reject a real alternative recorded as ADRs; ADRs append-only; architecture states rules only | [CLAUDE.md](../../CLAUDE.md#documentation-boundaries) | Agent | No | ADR structure (`adr.rs`) |
| Patent research before an in-house algorithm | [patent-research](../../.claude/skills/patent-research/SKILL.md), [patents.md](patents.md#patent-policy) | Agent; human fallback for statuses it cannot read | No | None |
| A migration for a breaking change to anything released | [CLAUDE.md](../../CLAUDE.md#breaking-changes) | Agent | No | None |
| Changes go to `main` through a pull request that the agent opens and a person merges | [CLAUDE.md](../../CLAUDE.md#finishing-a-change); [rule](tooling.md#agent-pull-requests) | Agent | No | None in the repository; branch rules on GitHub, if set |
| Description lists docs impact and breaking changes | [CLAUDE.md](../../CLAUDE.md#documentation-boundaries) | Agent | No | xtask and test changes only (`pr-check`) |
| `// SAFETY:` comment on each `unsafe` block; ask before writing `unsafe` | [CLAUDE.md](../../CLAUDE.md#memory-safety-and-unsafe) | Agent | No | Where `unsafe` may be (crate rules) |
| `thiserror` in libraries, `anyhow` in binaries, no `unwrap` in tests | [CLAUDE.md](../../CLAUDE.md#error-handling) | Agent | No | `unwrap`/`expect` lints |
| No wildcard imports; test naming; trait-object mocks; test layout | [CLAUDE.md](../../CLAUDE.md#testing) | Agent | No | None |
| 80% coverage on library crates | [CLAUDE.md](../../CLAUDE.md#testing) | Agent | No | None |
| `cargo audit` before a release | [CLAUDE.md](../../CLAUDE.md#dependency-policy) | Agent | No | Advisories (`deny`) |
| `cargo test` before committing | [CLAUDE.md](../../CLAUDE.md#build--test-commands) | Agent | No | CI `gate` |
| A comment on every `allow(clippy::…)` | [CLAUDE.md](../../CLAUDE.md#code-style) | Agent | No | None |
| Onboarding and user-guide procedures | [onboarding](../../.claude/skills/onboarding/SKILL.md), [user-docs](../../.claude/skills/user-docs/SKILL.md) | Agent | No | Marker syntax (`onboarding.rs`) |

## Instructions that overlap a check

An instruction to an agent, in CLAUDE.md, a skill, an agent guide or an onboarding issue, must not
only repeat a mechanical check or tell the agent to run one that runs anyway. An instruction that
overlaps a mechanical check may stay when it does at least one of these
([ADR-0011](../adrs/0011-agent-instructions-do-not-repeat-what-mechanical.md)):

- helps the agent write output that passes the check;
- says how to fix what the check reports;
- informs human review.
