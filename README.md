# <!-- onboarding:01-identity — the project's name and a one-line description --> Project

## Important Documentation

* [Instructions for Agents](CLAUDE.md)
* [Product Brief](docs/product/README.md)
* [Architectural Overview](docs/architecture/README.md)
* [Architectural Decision Records](docs/adrs/README.md)
* [Safety and Quality Checks](docs/architecture/checks.md)
* [Release Notes](docs/releases/)
* [User Guide](docs/user/README.md)

## Starting a project from this template

This repository is a template for a Rust workspace worked on by a developer and Claude Code
together: agent instructions, project skills, a documentation system with checks, a commit gate,
CI and a release pipeline. The parts specific to a project are left as marked placeholders, each
owned by an onboarding issue.

1. Create a repository from the template on GitHub, clone it, and do the one-time setup below.
2. File the onboarding issues: `cargo xtask onboard` (`--dry-run` first to see them). It needs
   the [GitHub CLI](https://cli.github.com), signed in to the new repository.
3. Work the issues in order. Each can be worked by asking Claude ("work onboarding issue #N") or
   by editing the files it names and then telling Claude it is done; the `onboarding` skill
   drives both. `cargo xtask onboarding-status` lists the placeholders left.
4. The last issue retires onboarding: from then on `cargo xtask check` fails on any placeholder
   left.

## Building and Running

One-time setup per clone:

1. Install Rust with [rustup](https://rustup.rs). The pinned toolchain in `rust-toolchain.toml`
   installs itself on first build. If `cargo` is not found, run `. ~/.cargo/env`.
2. Install the git hooks: `cargo xtask install-hooks`. Every commit then runs
   `cargo xtask precommit`.
3. Make sure `python3` is available. It runs the Claude Code commit guard in `.claude/hooks/`.
4. Optional, matching CI: `cargo install cargo-deny --locked`, then `cargo deny check`.

Then `cargo build` and `cargo test`. CLAUDE.md lists the other commands.

<!-- onboarding:09-release-pipeline — how to run the product, and `cargo xtask dist --zip` for a
release build -->
