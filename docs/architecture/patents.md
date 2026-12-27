# Patents

## Patent policy

A codec or algorithm may be implemented in-house, or used through a crate, only when every patent
covering it has expired or its owners have declared it royalty-free, with that evidence recorded
in an ADR. Otherwise it must be used through a platform SDK that licenses it, or approved by a
human through the `flag-risk` skill (tag `patent`) ([ADR-0005](../adrs/0005-expired-or-royalty-free-patents-may-be-implemented.md)).

The `patent-research` skill gathers the evidence, and records it in `docs/research/`. Each
candidate patent's legal status is read from Google Patents by the agent, with its source and
date; a human checks only the candidates whose lookup fails ([ADR-0010](../adrs/0010-the-agent-reads-patent-status-from-google-patents.md)).

The algorithms implemented in-house under this policy, each with its evidence: none yet.

<!-- onboarding:08-patent-research — scope the policy to the project's domain, or remove it -->
