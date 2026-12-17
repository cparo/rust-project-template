# Crates

## Crate map

Every crate lives at `crates/<name>/`. Modules within each crate are listed in that crate's
RustDoc, not here. Each crate's kind is also set in `crates/xtask/src/project.rs`, which
`cargo xtask check` reads.

<!-- onboarding:05-crate-layout — a row per crate as the first crates are added, and the ADR that
splits the workspace -->

| Crate | Kind | Holds |
|---|---|---|
| `xtask` | tooling | Repository tasks (see `docs/architecture/tooling.md` "Repository tasks (xtask)") |

The kinds, in tier order:

| Kind | Holds |
|---|---|
| core | Logic with no I/O and no platform-specific code |
| I/O | Files, network, storage and codecs, through `std` or portable crates |
| platform | Everything specific to one operating system, device or vendor |
| UI | The user interface |
| binary | The executable, which wires the other crates together |
| test support | Helpers used only by tests |
| tooling | Repository tasks, which no crate depends on |

## Dependency rules

- A crate may depend only on crates of its own kind or of a kind above it in this order: core,
  I/O, platform and UI, binary. Within a kind, dependencies must not form a cycle. Test support
  and tooling crates are outside the order.
- Only platform crates may contain platform-, device- or vendor-specific code, or depend on a
  system's bindings. Each platform crate's bindings are listed in `crates/xtask/src/project.rs`,
  and no other crate may depend on them.
- The platform crates must not depend on each other, and no type of a system's bindings may cross
  their interfaces.
- Only the binary crate may depend on a platform crate: on each for its own target only, named in
  one module, `src/platform.rs`, that picks by target.
- A UI crate must not depend on I/O or platform crates; it reaches them through interfaces that
  the binary crate supplies.
- A test support crate may be used only as a dev-dependency.
- Every crate sets `#![forbid(unsafe_code)]` in its root, unless `crates/xtask/src/project.rs`
  allows it `unsafe` code. A crate allowed `unsafe` in one module only sets `#![deny(unsafe_code)]`,
  and only that module allows it.
- Every crate inherits the workspace version, licence and lints.

<!-- onboarding:05-crate-layout — any crate allowed `unsafe` code, and where, with its ADR -->
