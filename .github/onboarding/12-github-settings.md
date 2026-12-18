---
title: Onboarding 12: Configure the GitHub repository
labels: onboarding, ready-for-human
---

## Goal

Some of the workflow lives in GitHub's settings rather than in files: the CI gate only protects
`main` if branch protection requires it. These steps need a repository admin; Claude can run the
`gh` commands with your approval, or you can use the web settings.

## What it owns

- No files. The repository's settings on GitHub.

## Questions

1. Protect `main`: require pull requests, and require every CI job in
   `.github/workflows/ci.yml` (the gate and MSRV jobs for each system, and
   `Dependencies (cargo deny)`) and `PR description (xtask and test changes)` from
   `.github/workflows/pr-description.yml` to pass. Who may bypass it?
2. Turn on Dependabot alerts and security updates; `.github/dependabot.yml` already proposes
   action updates.
3. Are sub-issues and issue dependencies available (they are used by these onboarding issues)?
4. Should the repository be marked as a template itself, or is it now just this project?

## How to work this issue

- **With Claude:** ask Claude Code to "work onboarding issue #N", with this issue's number. It
  asks the questions above one at a time, with a recommendation for each, and writes the answers
  into the files.
- **By hand:** edit the files above yourself, then tell Claude Code "onboarding issue #N is done,
  please review". It checks the edits against the questions, records decisions, and opens the
  pull request.

Either way the `onboarding` skill (`.claude/skills/onboarding/SKILL.md`) drives the work.

## Done when

- `cargo xtask onboarding-status --issue 12-github-settings` reports no markers left.
- `cargo xtask check` and `cargo test` pass.
- The protection rule exists and a test pull request shows the required checks.
