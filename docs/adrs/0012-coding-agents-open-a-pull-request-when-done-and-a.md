# ADR-0012 — Coding agents open a pull request when done and a person merges it

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-26
- **Issue:** —
- **Architecture:** [Agent pull requests](../architecture/tooling.md#agent-pull-requests)

## Context

Agents stopped at the end of a change to ask whether to commit and open a pull request, though the
developer wants one by default. After opening one, an agent could also spend time following CI and
the merge state, which does not help the developer: they see both on the pull request when they
review it. What usually comes next, once it is merged, is returning to an up-to-date `main`.

## Decision

- An agent that finishes a plan or prompt changing the repository commits and opens a pull request
  without asking, unless the plan or prompt says otherwise.
- A person reviews and merges every pull request. The agent does not merge, approve or enable
  auto-merge.
- The agent does not check CI results or merge state unless asked.
- The agent offers to switch to `main` and pull once the pull request is merged.

## Alternatives considered

- **Ask before each commit or pull request** — it adds a step where the default is already known,
  and review of the pull request already controls what reaches `main`.
- **Have the agent watch CI and the merge** — it keeps a local session busy for something the
  reviewer sees anyway.
- **Let the agent merge when CI passes** — the session that wrote a change would also decide that
  it lands. If manual review of every pull request is ever replaced, it should be by separately
  controlled automation that still sends defined cases to a person.

## Consequences

- Work reaches GitHub without a separate confirmation; a prompt that should stay local has to say
  so.
- A CI failure is noticed at review, not by the session that caused it. The commit gate and
  `cargo test` catch most failures locally first.
- The agent learns of a merge only from the developer. Adopting merge automation would reopen this
  record, including whether checking for the merge becomes useful.
- Nothing in the repository enforces this. Branch rules on GitHub can require the review
  (`.github/onboarding/12-github-settings.md`).
