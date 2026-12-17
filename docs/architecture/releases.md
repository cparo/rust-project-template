# Releases

## Versions

The release version is `version` in the root `Cargo.toml`'s `[workspace.package]`; every crate
sets `version.workspace = true`, and `cargo xtask check` reports a crate whose version differs.

## Release artifacts

A release is a `vX.Y.Z` git tag and a GitHub Release with one zip for each system in
`RELEASE_TARGETS` in `crates/xtask/src/project.rs`, named
`<display name>-<version>-<system>.zip`.

- `cargo xtask dist` builds the binary crate named by `BINARY_CRATE` in
  `crates/xtask/src/project.rs` in release mode, and writes the folder
  `target/dist/<display name>-<version>-<system>/` holding the executable, the
  [licence notices](#licence-notices) and the project's own licence files, and nothing else. It
  fails on a system and processor that `RELEASE_TARGETS` does not list.
- `cargo xtask dist --zip` zips that folder beside it: with `ditto -c -k --sequesterRsrc
  --keepParent` on macOS, Windows' own `tar.exe` by its full path on Windows, and `zip` elsewhere.

<!-- onboarding:09-release-pipeline — the artifact's contents if more than the executable, and
any signing -->

## Licence notices

`THIRD-PARTY-NOTICES.txt` covers every crate reached from the binary crate along normal (not
build or dev) dependency edges for the target being released, sorted by name and version. Each
entry is a header (name, version, licence expression) followed by the verbatim contents of the
crate's files named `LICENSE*`, `LICENCE*`, `COPYING*`, `NOTICE*` or `COPYRIGHT*` and its
`license-file`. A crate with none gets the standard text of a licence its expression offers: MIT
with its authors as copyright holders, else Apache-2.0, else BSL-1.0. A crate with none of these
fails `dist` unless `NOTICE_OVERRIDES` in `crates/xtask/src/project.rs` gives the reason it needs
no text ([ADR-0006](../adrs/0006-release-licence-notices-are-generated-in-xtask.md)).

## Publishing

`.github/workflows/release.yml` runs on a pushed `v*` tag. Its first job fails unless the tag is
`v` followed by the workspace version and `docs/releases/<tag>.md` exists and has no
`TO BE FILLED IN`. A job for each system then runs the workspace tests and builds the zip, with
read-only permissions. One more job needs them all. It alone has `contents: write`, it checks out
and runs nothing of the project, and it creates the GitHub Release with every zip, each named in
full, and the notes file as its notes
([ADR-0007](../adrs/0007-one-job-publishes-a-release-once-every-system-s.md)).
