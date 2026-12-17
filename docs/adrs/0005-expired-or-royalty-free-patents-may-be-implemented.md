# ADR-0005 — Expired or royalty-free patents may be implemented; others need a licensing SDK or review

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-17
- **Issue:** —
- **Architecture:** [Patent policy](../architecture/patents.md#patent-policy)

## Context

Adopted with the template. A project made from it may keep this decision or supersede it with a new record during onboarding.

Without a policy, every codec or algorithm with any patent history would need review, which blocks
algorithms whose patents expired long ago. With none, an agent could implement a technique still
under patent without anyone noticing.

## Decision

A codec or algorithm may be implemented in-house or used through a crate only if all covering
patents have expired, or its owners have declared it royalty-free, with that evidence in an ADR.
Otherwise it goes through a platform SDK that licenses it, or needs human approval through
`flag-risk` (tag `patent`). The `patent-research` skill gathers the evidence.

## Alternatives considered

- **Platform SDK or review only** — safest, but classic algorithms with long-expired patents would
  need review.
- **Human review for every codec and named algorithm** — turns routine work into review queues.
- **No policy** — leaves patent exposure to chance.

## Consequences

- Each in-house codec or patented-history algorithm needs an ADR citing the expiry or royalty-free
  declaration. The agent gathers the evidence; uncertain cases go to `flag-risk`.
- This is not legal advice; doubtful cases still go to a human.
- Onboarding issue `08-patent-research` scopes this policy to the project's domain, or supersedes
  this record if the project has no exposure worth the process.
