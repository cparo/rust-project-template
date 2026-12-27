# ADR-0013 — A request that names a gated action is its approval

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-26
- **Issue:** —
- **Architecture:** [Agent approval gates](../architecture/tooling.md#agent-approval-gates)

## Context

CLAUDE.md "When to Stop and Ask a Human" was written and tested mostly with Claude Opus 5.5.
Anthropic's guide for Claude Opus 5.6 says it can be more cautious than a task needs, and that a
user's go-ahead may not be enough for it where a rule requires approval. Three parts of the list
could invite needless stops:

- It did not say whether asking for an action also approves it.
- It gated any `Cargo.lock` change, which contradicted the pre-approval of `thiserror` and
  `anyhow` and caught version changes of the project's own crates.
- It gated anything that might "affect people outside the immediate work", which almost any change
  could.

These came from reading the list against the guide, not from observed failures. In one trial of each
of four tasks on Claude Opus 5.6, the old and new wording behaved alike: neither stopped at a crate
the developer had named, and both stopped at one the developer had not.

## Decision

- A developer's request or approved plan that names the specific action is the approval for it, and
  covers nothing it does not name. Records that a rule asks for are still made.
- The dependency gate covers adding, upgrading or replacing a third-party crate, except the crates
  CLAUDE.md "Dependency Policy" pre-approves.
- The gate on affecting other people names its actions: messaging or assigning them, publishing a
  release, and changing settings others share. An agent's own pull requests and issues in this
  repository are exempt.

## Alternatives considered

- **Keep the gates as they were** — the developer could be asked again about what they had just
  requested, and the contradiction on pre-approved crates would remain.
- **Add Anthropic's sample text on check-ins to CLAUDE.md** — it is meant for applications that
  call the API directly, and it makes the model less likely to follow some other instructions.
- **Let any general go-ahead lift the gates** — "just finish it" would then approve a dependency or
  a security trade-off the developer never saw.

## Consequences

- An action the developer names goes ahead without the options and trade-offs a `flag-risk` brief
  would have set out.
- An effect on other people that is not one of the named actions no longer stops the agent.
- Whether an action was named is the agent's judgment; no mechanical check enforces it.
