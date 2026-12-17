---
title: Onboarding: set up this project from the template
labels: onboarding
---

This project was made from a template. Its sub-issues fill in what the template left for each
project: the name and product brief, licence, platforms, crates, domain rules, and which optional
parts (patent research, releases, user guide) to keep.

The places to fill in are marked `<!-- onboarding:<slug> … -->` in Markdown and
`TODO(onboarding:<slug>)` in code; each sub-issue owns the markers with its slug.
`cargo xtask onboarding-status` lists what is left.

Work the sub-issues in order, as their blocking relations allow. Each can be worked by
discussion with Claude Code or by editing the files yourself and asking Claude to review; each
sub-issue says how. The last one retires onboarding, after which `cargo xtask check` fails on any
marker left.
