---
name: onboarding
description: Work one onboarding issue of a project made from this template, by discussion or by reviewing the developer's own edits. Use when asked to work, finish or check an onboarding issue, or when the developer says they have filled in an onboarding issue by hand.
---

# Work an onboarding issue

Each onboarding issue owns the placeholders marked with its slug: `<!-- onboarding:<slug> … -->`
in Markdown and `TODO(onboarding:<slug>)` in code and configuration. The issue body, in GitHub
and in `.github/onboarding/<slug>.md`, lists its files and questions. An issue is finished when
its markers are gone and what replaced them is true for this project.

1. **Read the issue.** `gh issue view <N>`, then `.github/onboarding/<slug>.md` for the same text.
   Check that the issues blocking it are closed; if one is open, say so and ask whether to go on.
2. **Branch from the latest `main`:** `git fetch origin`, then a branch named
   `onboarding/<slug>` from `origin/main`.
3. **List what it owns:** `cargo xtask onboarding-status --issue <slug>`. Read each marked
   place, and what the issues before it decided.
4. **Ask which way to work**, unless the request already said:
   - **Discuss:** you ask, the developer answers, you write.
   - **By hand:** the developer edits the files, then tells you it is done.
5. **Discuss mode.** Ask the issue's questions one at a time, as the `grilling` skill does: each
   with your recommended answer and why, drawn from the product brief and earlier answers.
   Challenge vague answers. After each answer, write it into the files that own it and remove
   that marker. Do not batch the questions into one message.
6. **By-hand mode.** Show the files and markers from step 3, and wait. When the developer says
   it is done, review the edits against the issue's questions: anything missing, contradictory,
   or that still reads as the template's. Put what you find to them, and fix what they agree to.
7. **Record what was decided.**
   - A design decision, or a change to a seed ADR's decision: the `new-adr` skill, decided by the
     developer. A seed ADR the issue overturns is superseded, never edited.
   - A choice CLAUDE.md "When to Stop and Ask a Human" lists (a dependency, a licence, security):
     the `flag-risk` skill first.
   - Architecture rules go in `docs/architecture/`, reasons in the ADR (CLAUDE.md
     "Documentation Boundaries").
8. **Verify:** `cargo xtask onboarding-status --issue <slug>` reports no markers left, and
   `cargo xtask check` and `cargo test` pass. When a heading changed, run
   `cargo xtask generate-architecture-index` first.
9. **Commit and open a pull request** whose description lists the docs impact (CLAUDE.md
   "Documentation Boundaries") and says `Closes #<N>`.

Done when the pull request is open, its checks pass, and the developer has been asked to review
it.

## Notes

- Some issues offer removing a part of the template (patent research, the release pipeline, the
  user guide). Removing it means deleting its files, its mentions in CLAUDE.md, README.md and
  `docs/architecture/`, and its markers, and recording the removal in an ADR.
- The last issue, `13-retire-onboarding`, deletes `.github/onboarding/`, this skill, and the
  `onboard` command (`crates/xtask/src/onboard.rs`); `cargo xtask check` then fails on any marker
  left anywhere.
