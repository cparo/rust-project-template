# ADR-0011 — Agent instructions do not repeat what mechanical checks enforce

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2026-12-26
- **Issue:** —
- **Architecture:** [Instructions that overlap a check](../architecture/checks.md#instructions-that-overlap-a-check)

## Context

CLAUDE.md, the skills and the onboarding issues told agents to run clippy and
`cargo xtask check`, sometimes several times over, although the commit gate and CI run them
regardless ([checks](../architecture/checks.md#mechanical-checks)). Such lines take up context on
every task and guarantee nothing the check does not. They also drift: CLAUDE.md allowed
`.expect()` in a binary's `main()`, which the `expect_used` lint fails.

Other instructions overlap a check but still earn their place. Knowing the rule on `unwrap` before
writing code avoids a failed commit and a rewrite.

## Decision

- An instruction to an agent must not only repeat a mechanical check, or tell the agent to run one
  that runs anyway.
- An overlapping instruction may stay when it helps the agent write output that passes, says how
  to fix what the check reports, or informs human review.

## Alternatives considered

- **Remove every instruction a check covers** — the agent would learn the rules only by failing
  the gate, and pay for each one with a rewrite.
- **Keep the repetition as a safeguard** — the check already runs whether or not the agent follows
  the instruction, so the repetition adds length and a second copy to keep correct.
- **Prune once without recording the rule** — the next skill or guide would bring the repetition
  back.

## Consequences

- Agents may meet a gate failure at commit time that an earlier manual run would have shown.
- `cargo test` stays an instruction, because the commit gate does not run it. So does `cargo audit`
  before a release, because the release workflow checks no advisories.
- Adding a mechanical check means looking for instructions it makes redundant. Weakening or
  removing one means looking for rules that then need stating.
- Nothing enforces this rule mechanically; review does.
