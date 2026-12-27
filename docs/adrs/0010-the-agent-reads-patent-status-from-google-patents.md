# ADR-0010 — The agent reads patent status from Google Patents and a human checks only when that fails

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-26
- **Issue:** —
- **Architecture:** [Patent policy](../architecture/patents.md#patent-policy)

## Context

The `patent-research` skill stopped after listing candidates so that a human could look up each
patent's legal status by hand. Most candidates turn out lapsed or expired, and the agent can
already fetch the same Google Patents page the human would read, so that stop cost the most human
time while adding the least judgement. Google Patents' legal status is Google's own estimate, not
a legal conclusion, and its pages are not always reachable by an agent.

## Decision

The `patent-candidates` agent reads each candidate's legal status from its Google Patents page
and records it, with the source and date, when the page loads, matches the publication number and
gives a status that maps clearly to one of the note's Status values. Only candidates whose lookup
fails go to a human. The skill, its agents and every research note state that they are a
demonstration and not a substitute for legal counsel.

## Alternatives considered

- **A human checks every status** (the previous flow): the most reliable, but it spends a review
  on every candidate, most of them plainly lapsed.
- **A licensed patent-search or legal-status API**: authoritative data and no scraping, but it
  needs a paid account, credentials and a new dependency; too heavy for a template whose patent
  workflow is a demonstration. It remains the recommended path for production use.
- **Also try USPTO Patent Center or Espacenet before falling back to a human**: more lookups would
  succeed, but each source maps statuses differently, and the fallback keeps the human in the loop
  for the rare misses.

## Consequences

- Statuses are trusted from Google's estimate, which can lag or be wrong (for example a late fee
  payment or a reinstatement). The note records the source of each status so a reviewer can
  recheck it, and doubtful verdicts still go to `flag-risk`.
- Patent ADRs name the agent, not a human, as the checker for statuses it resolved.
- A project that needs legal-grade evidence should replace the Google Patents lookup with a
  licensed API and record that in a new ADR superseding this one.
