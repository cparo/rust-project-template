# Architecture: <!-- onboarding:01-identity — the project's name --> Project

This is an overview of how this application is built.

For the reasons _behind_ our design choices, see our [ADRs](../adrs/README.md).

"Must", "should", and "may" are used according to the conventions defined by the Network Working
Group and IETF. In short:
* "Must" means an absolute requirement.
* "Should" means a recommendation which may be ignored - but only if discussed with or flagged for
  explicit review by a human.
* "May" means an option which can be exercised when it makes sense to do so.

Within this document, "module" refers to the general concept of an interface-bearing unit of
functionality as defined in the `codebase-design` skill. The phrase "Rust module" is used where
specifically describing Rust's own unit of organization below the level of a "crate".

Architecture is documented here down to the level of the application's crates and a _listing_ of
the modules present in each crate. All lower-level documentation (for Rust modules, functions,
methods, etc) belongs _only_ in the RustDoc commentary provided alongside the things being
documented.

## Design Principles

The principles every crate and module follows are in [Design Principles](principles.md).

## Modules

<!-- BEGIN GENERATED INDEX: run `cargo xtask generate-architecture-index` -->

- [Safety and Quality Checks](checks.md)
  - [Mechanical checks](checks.md#mechanical-checks)
  - [Agent-followed checks](checks.md#agent-followed-checks)
  - [Instructions that overlap a check](checks.md#instructions-that-overlap-a-check)
- [Crates](crates.md)
  - [Crate map](crates.md#crate-map)
  - [Dependency rules](crates.md#dependency-rules)
- [Licensing](licensing.md)
  - [Project licence](licensing.md#project-licence)
  - [Dependency licences](licensing.md#dependency-licences)
- [Patents](patents.md)
  - [Patent policy](patents.md#patent-policy)
- [Design Principles](principles.md)
  - [Crates map to a logical subsystem or collection of modules of a similar shape and purpose](principles.md#crates-map-to-a-logical-subsystem-or-collection-of-modules-of-a-similar-shape-and-purpose)
  - [Separating platform-dependent and platform-independent code](principles.md#separating-platform-dependent-and-platform-independent-code)
  - [Avoidance of cyclical dependencies](principles.md#avoidance-of-cyclical-dependencies)
  - [Give things in interfaces names that describe what they mean to end users](principles.md#give-things-in-interfaces-names-that-describe-what-they-mean-to-end-users)
  - [Give implementation details names that describe what they do](principles.md#give-implementation-details-names-that-describe-what-they-do)
- [Releases](releases.md)
  - [Versions](releases.md#versions)
  - [Release artifacts](releases.md#release-artifacts)
  - [Licence notices](releases.md#licence-notices)
  - [Publishing](releases.md#publishing)
- [Developer Tooling](tooling.md)
  - [Repository tasks (xtask)](tooling.md#repository-tasks-xtask)
  - [Onboarding markers](tooling.md#onboarding-markers)
  - [Onboarding issues](tooling.md#onboarding-issues)
  - [Commit gate](tooling.md#commit-gate)
  - [Continuous integration](tooling.md#continuous-integration)
  - [Pull request checks](tooling.md#pull-request-checks)
  - [Agent approval gates](tooling.md#agent-approval-gates)
  - [Agent pull requests](tooling.md#agent-pull-requests)

<!-- END GENERATED INDEX -->
