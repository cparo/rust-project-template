# Licensing

## Project licence

The project is licensed under `MIT OR Apache-2.0`. Every crate in the workspace must inherit this
with `license.workspace = true`
([ADR-0001](../adrs/0001-the-project-is-licensed-mit-or-apache-2-0-and.md)).

<!-- onboarding:03-licence — confirm the licence, or record the new one here with its ADR -->

## Dependency licences

Every dependency, direct or transitive, built for a supported target must carry a licence on the
allowlist in `deny.toml`. `cargo deny check` enforces this in CI, over the dependency graph of the
targets `deny.toml` lists only.

An advisory may be ignored only by its ID, with its reason, in `deny.toml`, after human review,
recorded in an ADR and listed here.

A dependency that triggers a rustc future-incompatibility lint stays only after human review,
recorded in an ADR and listed here.

Copyleft licences (GPL, LGPL, AGPL, and weak copyleft such as MPL) must not be added to the
allowlist without human review, raised with the `flag-risk` skill ([ADR-0001](../adrs/0001-the-project-is-licensed-mit-or-apache-2-0-and.md)).
