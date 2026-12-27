---
title: Onboarding 08: Keep and scope, or remove, patent research
labels: onboarding, ready-for-human
blocked_by: 06-domain-constraints
---

## Goal

The template carries a patent policy (ADR-0005, `docs/adrs/0005-expired-or-royalty-free-patents-may-be-implemented.md`),
the `patent-research` skill, and its `patent-candidates` and `patent-claims` agents. They suit a
project that implements codecs or published algorithms in-house; others may not need them. They
are a demonstration, not a substitute for legal counsel: the agent reads legal status from Google
Patents (ADR-0010), and a project that needs legal-grade evidence should swap in a licensed
patent-search or legal-status API, recorded in a new ADR.

## What it owns

- `docs/architecture/patents.md`.
- If kept: the skill's description and examples, fitted to the domain.
- If removed: `.claude/skills/patent-research/`, `.claude/agents/patent-*.md`,
  `docs/architecture/patents.md`, `docs/research/`, and their mentions in CLAUDE.md (the
  `patent` trigger, "Project Skills") and the `flag-risk` skill.

## Questions

1. Will the project implement codecs, compression, signal processing, cryptography or other
   algorithms with a patent history?
2. If so, which areas should the skill expect, so its description fires on them?
3. If not, is removing the policy acceptable, knowing a later need would bring it back?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 08-patent-research` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- If removed, a new ADR supersedes ADR-0005.
