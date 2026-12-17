# Patents

## Patent policy

A codec or algorithm may be implemented in-house, or used through a crate, only when every patent
covering it has expired or its owners have declared it royalty-free, with that evidence recorded
in an ADR. Otherwise it must be used through a platform SDK that licenses it, or approved by a
human through the `flag-risk` skill (tag `patent`) ([ADR-0005](../adrs/0005-expired-or-royalty-free-patents-may-be-implemented.md)).

The `patent-research` skill gathers the evidence, and records it in `docs/research/`.

The algorithms implemented in-house under this policy, each with its evidence: none yet.

<!-- onboarding:08-patent-research — scope the policy to the project's domain, or remove it -->
