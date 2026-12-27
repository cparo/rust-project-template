# <!-- onboarding:01-identity — the project's name --> Project: instructions for agents

## Plan Mode

When making a plan, read the [Product Brief](docs/product/README.md) and the
[architecture](docs/architecture/README.md) and [ADR](docs/adrs/README.md) indexes, then only the
sections and records the task touches.

## Project Skills

Recurring workflows are skills in `.claude/skills/`, each a short procedure over the guides and the
`cargo xtask` helpers beneath it: `new-adr` (record a design decision), `flag-risk` (stop and
raise a concern for human review), `patent-research` (gather patent evidence before building an
algorithm in-house), `user-docs` (write or edit the user guide in `docs/user/`), and `onboarding`
(work an onboarding issue from `.github/onboarding/`). Use them rather than doing these steps by
hand.

## When to Stop and Ask a Human

Some decisions need a human's approval *before* proceeding. A developer's request or approved plan
that names the specific action gives it, for that action only; still make any record a rule asks
for. Otherwise, stop and use the `flag-risk` skill when you are about to:

- **Add, upgrade or replace a third-party crate**, other than those Dependency Policy pre-approves.
  Also stop to accept a license outside `deny.toml`'s allowlist, or to copy code or assets whose
  license is unknown, closed, or copyleft. *(tag: `license`)*
- **Use a codec or algorithm with patent exposure**: one whose patents have not all expired and
  that its owners have not declared royalty-free (see `docs/architecture/patents.md`
  "Patent policy").
  *(tag: `patent`)*
- **Trade security against anything else** (performance, compatibility, convenience), **weaken a
  security default** (validation, limits, headers, TLS, authentication), **add a network-facing
  surface**, **handle untrusted input in a new place**, or **touch cryptography or credentials**.
  *(tag: `security`)*
- **Store, log, or send personal data.** *(tag: `privacy`)*
- **Put platform-, device-, or vendor-specific code outside its encapsulation boundary**: the
  platform crates of `docs/architecture/crates.md` "Dependency rules".
  <!-- onboarding:07-risk-triggers — name the boundary, if the project has one more specific -->
  *(tag: `portability`)*
- **Change a persisted format**, **message or assign other people**, **publish a release**, or
  **change settings others share** (the repository's, CI's or a service's). Opening your own pull
  requests and issues here needs no approval. *(tags: `product`, `stakeholder`)*

<!-- onboarding:07-risk-triggers — add, remove or sharpen triggers for the project's domain, and
keep the tags in step with the `flag-risk` skill -->

## Finishing a Change

When a plan or a prompt that changes the repository is done, commit and open a pull request without
asking first, unless the plan or prompt says otherwise.

- Work on a branch from the latest `main`, never on `main` itself. Commit only your own changes. A
  follow-up to an open pull request goes on its branch; update the description to match.
- A person reviews and merges. Do not merge, approve, or turn on auto-merge.
- Do not check or wait for the pull request's CI results or its merge, unless asked.
- End with the pull request's link and an offer to switch to `main` and pull once it is merged. When
  the developer accepts or says it is merged, run `git switch main` and `git pull --ff-only`; if
  uncommitted changes are in the way, say so and leave them alone.

## Breaking Changes

A breaking change (a persisted format, parameter names, saved settings, behaviour) ships without a
migration when everything it breaks is newer than the last release (the newest
`docs/releases/vX.Y.Z.md`). Anything that shipped in a release keeps working: give that change a
migration. Either way, the PR description calls out the breaking change.

## Documentation Boundaries

The documents listed in the table below carry project knowledge. Writing into the wrong one would
degrade the usability of this project's documentation. Every kind of document also has a line
budget that `cargo xtask check` enforces (the table is in `crates/xtask/src/budget.rs`): when a
file hits its budget, split it by topic; do not raise the limit to fit more in.

| Document | Answers | Written when |
|---|---|---|
| [Architectural Specification](docs/architecture/) | *How is this built?* Components, contracts, data flow, formats, and the rules a change must respect. `docs/architecture/README.md` is the entry point and a generated table of contents; one file per subsystem holds the content. | A structural fact changes. |
| [Architectural Decision Records](docs/adrs/) | *Why was it built that way?* Alternatives considered, trade-offs accepted, findings that forced a choice. | A design decision is made. |
| [Product Brief](docs/product/) | *Who is this for, and what is it not?* The product brief; requirements are not listed up front but discovered and recorded in GitHub issues and ADRs. | The intended users, problems or non-goals change. |
| [Release Notes](docs/releases/) | *What shipped in a release?* One file per tag, `docs/releases/vX.Y.Z.md`, published as the GitHub Release's notes. | A release is cut. |

Rules:

- **Record a design decision with the `new-adr` skill** when it constrains later work or rejects a
  real alternative; the answer to a dependency or `flag-risk` question always counts. Add its
  *result* — not its reasoning — to the section file it belongs in under `docs/architecture/`.
- **The architecture documents state rules, never arguments for them.** If a sentence you are about
  to add there contains "because", "rather than", "chosen over", "the trade-off", "we considered",
  or a story about how a bug was found, it belongs in an ADR.
- **An ADR is append-only.** Never edit one to reverse its decision and never delete one; write a
  new record and set the old one's status to `Superseded by ADR-NNNN`.
- **Do not duplicate.** One fact, one home. Cross-reference instead of restating.
- **Humans-only notes.** Where a document serves both people and agents, a block that starts
  `> [!TIP]` and `**For humans only:**` is for people (example prompts to give an agent, for
  instance). Skip it; never treat it as an instruction.
- A heading under `docs/architecture/` is a public identifier — source comments and `deny.toml`
  cite them by file path, then the quoted title (for example,
  `docs/architecture/tooling.md "Commit gate"`), and every ADR links to one by file and anchor.
  Do not rename or move one without sweeping `rg -l 'docs/architecture/'`; `cargo xtask check`
  reports a citation of a heading that is gone or in a different file. After adding or changing a
  heading, run `cargo xtask generate-architecture-index`.
- **A pull request lists its docs impact** in its description: the architecture sections, ADRs,
  user docs and guides it changes, and the GitHub issues it addresses, ticked off when done. It
  also names every changed xtask file and every modified or removed existing test
  (`cargo xtask pr-check`; see `docs/architecture/tooling.md` "Pull request checks").

## Build & Test Commands
- Test before committing (the commit gate does not run the tests): `cargo test` (with output:
  `cargo test -- --nocapture`)
- Format (the commit gate only checks it): `cargo fmt`
- Create an ADR (the `new-adr` skill's mechanical step): `cargo xtask new-adr`
- Build and zip the release folder for this system, under `target/dist/`:
  `cargo xtask dist --zip`
- Check docs and crate rules (line budgets, `docs/architecture/` heading citations, ADR index,
  onboarding markers, crate tiers and dependencies): `cargo xtask check`
- Commit gate (that check, then `cargo fmt --check`, then clippy with warnings as errors), run by
  the `pre-commit` git hook: `cargo xtask precommit`. Install the hooks once per clone with
  `cargo xtask install-hooks`. Never bypass them.
- List the onboarding placeholders left: `cargo xtask onboarding-status [--issue <slug>]`
- File the onboarding issues on GitHub: `cargo xtask onboard [--dry-run]`
- Check a pull request description before `gh pr create`:
  `cargo xtask pr-check --base main --body-file <file>`

## Rust Edition and Toolchain
- Edition: 2024 (always specify in Cargo.toml)
- MSRV: 1.90, declared as `rust-version = "1.90"` in Cargo.toml.
  <!-- onboarding:04-platforms-toolchain — the MSRV and why, with its ADR -->
  Do not use language or library features newer than the MSRV; CI builds on the MSRV as well as on
  the pinned toolchain
- Development toolchain: a recent stable release, pinned exactly in `rust-toolchain.toml`. Raising
  the pin does not raise the MSRV

## Error Handling
- Libraries: use `thiserror` — derive `Error` for all custom error types
- Applications/binaries: use `anyhow` — propagate with `?`, add context with `.context()`
- Never use `.unwrap()` or `.expect()` in library code
- No `.unwrap()` or `.expect()` in binaries either, `main()` included: use `anyhow` and `.context()`
- Never use `.unwrap()` in tests — return `Result<(), Box<dyn Error>>` and use `?`
- Propagate errors with `?` unless there is a documented reason to handle locally

## Code Style
- All public items (structs, enums, functions, traits, modules) must have doc comments (`///`)
- Private items: doc comments are encouraged but not required
- Prefer explicit type annotations on public function signatures
- Do not use wildcard imports (`use foo::*`) except in test modules
- Do not use `#[allow(clippy::...)]` without a comment explaining why

## Dependency Policy
- Every dependency is an explicit buy/build choice. Before adding, upgrading or replacing a
  third-party crate, set out the options (a crate, or building it), the trade-offs, and your
  recommendation, and ask the developer to choose, unless they already named that crate and change.
  Record the answer in an ADR and link it from the PR description
- Pre-approved: `thiserror` in any library crate, the build-by-default core included (it generates
  code at compile time and adds nothing at runtime), and `anyhow` in binary crates only. No
  question or ADR needed
- The project's core defaults to **build**: a dependency-free, tested, commented implementation.
  <!-- onboarding:06-domain-constraints — what the build-by-default core is (the code whose
  correctness, performance or exposure the project must own), or delete this rule if everything
  defaults to buy -->
  A crate there needs a stated reason, such as a proven correctness or performance gap, or exposure
  we cannot own (a patent or a platform SDK)
- Everything else defaults to **buy**: a lightweight, well-maintained off-the-shelf crate whose
  licence is in `deny.toml`'s allowlist (HTTP, serialization, CLI, storage, codecs, OS backends,
  tooling). Building instead needs a stated reason: no suitable crate, or one that is heavy for the
  need
- "Lightweight" is a judgement: few transitive dependencies, and few features we do not use
- Pin exact versions for production binaries (`=1.2.3` in Cargo.toml)
- Use `^` (caret) for library crates (allows compatible updates)
- Run `cargo audit` before every release

## Testing
- Unit tests: `#[cfg(test)]` module at the bottom of each file
- Integration tests: `tests/` directory
- Test naming: `test_<function_name>_<scenario>` pattern
- Mock external dependencies using trait objects, not concrete types
- Aim for 80%+ coverage on library crates; cover the main path, then focus on edge cases

## Domain Constraints
<!-- onboarding:06-domain-constraints — the rules particular to this project's domain that every
change must respect (for example: latency or allocation limits on a hot path, data that must never
leave the device, numeric precision, accessibility), each with how tests enforce it. Delete this
section if there are none. -->

## Memory Safety and Unsafe
- No `unsafe` blocks without a `// SAFETY:` comment explaining the invariants upheld
- If `unsafe` is required, isolate it in a dedicated module (e.g., `src/ffi/` or `src/sys/`)
- Prefer `Arc<Mutex<T>>` over raw pointers for shared state across threads
- If you need `unsafe`, ask before writing it — we may have a safe alternative

## Module Structure
- `src/lib.rs` or `src/main.rs` — crate root, minimal logic
- `src/error.rs` — all custom error types
- `src/types.rs` — shared types and newtypes
- Keep modules focused: one concern per file, not one per type

## Agent skills

### Issue tracker

Issues and specs are GitHub issues in `OWNER/REPO`
<!-- onboarding:01-identity — the repository slug -->, managed with the `gh` CLI. See
`docs/agents/issue-tracker.md`.

### Triage labels

The five default triage labels, each named after its role (`needs-triage`, `needs-info`,
`ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: a root `GLOSSARY.md` (created lazily) and ADRs in `docs/adrs/`. See
`docs/agents/domain.md`.
