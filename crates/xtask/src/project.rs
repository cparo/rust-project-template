//! The project-specific facts the repository tasks need, kept in this one file so the rest of
//! `xtask` stays generic. Each table mirrors a section of the architecture documents; change both
//! together.

use crate::crate_rules::{Kind, Platform};
use crate::dist::ReleaseTarget;

// TODO(onboarding:01-identity): the product's display name, used in release artifact names and
// the licence notices' heading.
/// The product's display name.
pub const DISPLAY_NAME: &str = "Project";

// TODO(onboarding:09-release-pipeline): the binary crate a release ships, once it exists, such as
// `Some("my_app")`. Until then `cargo xtask dist` and the licence notices refuse to run.
/// The workspace crate whose executable a release ships, and the only crate that may depend on a
/// platform crate (docs/architecture/crates.md "Dependency rules").
pub const BINARY_CRATE: Option<&str> = None;

/// The only file of [`BINARY_CRATE`] that may name a platform crate.
pub const BINARY_PLATFORM_MODULE: &str = "src/platform.rs";

// TODO(onboarding:05-crate-layout): one row per workspace crate, with its kind from
// docs/architecture/crates.md "Crate map". A new crate gets a row when it is created.
/// Every workspace crate and its kind, as in the crate map.
pub const CRATES: &[(&str, Kind)] = &[("xtask", Kind::Tooling)];

// TODO(onboarding:05-crate-layout): one entry per platform crate, if the project has any.
/// Every crate of [`Kind::Platform`]. Only these crates may hold platform-specific code.
pub const PLATFORMS: &[Platform] = &[];

// TODO(onboarding:05-crate-layout): crates allowed `unsafe` code anywhere, if any.
/// Crates allowed to contain `unsafe` code anywhere.
pub const UNSAFE_ALLOWED: &[&str] = &[];

// TODO(onboarding:05-crate-layout): crates allowed `unsafe` in one module only, as
// `("crate", "src/sys")`, if any.
/// Crates allowed `unsafe` in one module and its submodules only, and that module's path without
/// `.rs`.
pub const SCOPED_UNSAFE: &[(&str, &str)] = &[];

// TODO(onboarding:09-release-pipeline): the systems a release is built for. Each is built on a
// host of that system and processor; docs/architecture/releases.md "Release artifacts" lists them.
/// The systems a release ships for.
pub const RELEASE_TARGETS: &[ReleaseTarget] = &[
    ReleaseTarget {
        os: "macos",
        arch: "aarch64",
        triple: "aarch64-apple-darwin",
        label: "macos-arm64",
    },
    ReleaseTarget {
        os: "linux",
        arch: "x86_64",
        triple: "x86_64-unknown-linux-gnu",
        label: "linux-x86_64",
    },
    ReleaseTarget {
        os: "windows",
        arch: "x86_64",
        triple: "x86_64-pc-windows-msvc",
        label: "windows-x86_64",
    },
];

/// Crates whose licence ships no file and needs no text, by name, with the reason. Such a crate
/// gets a header and the reason in the notices, but no text.
pub const NOTICE_OVERRIDES: &[(&str, &str)] = &[];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crates_table_has_no_duplicates() {
        for (i, (name, _)) in CRATES.iter().enumerate() {
            assert!(
                !CRATES[i + 1..].iter().any(|(n, _)| n == name),
                "{name} listed twice"
            );
        }
    }

    #[test]
    fn test_platforms_are_the_platform_crates() {
        let listed: Vec<&str> = CRATES
            .iter()
            .filter(|(_, kind)| *kind == Kind::Platform)
            .map(|(name, _)| *name)
            .collect();
        let described: Vec<&str> = PLATFORMS.iter().map(|p| p.name).collect();
        assert_eq!(listed, described);
    }

    #[test]
    fn test_release_targets_have_distinct_labels() {
        for (i, target) in RELEASE_TARGETS.iter().enumerate() {
            assert!(
                !RELEASE_TARGETS[i + 1..]
                    .iter()
                    .any(|t| t.label == target.label || (t.os, t.arch) == (target.os, target.arch)),
                "{} listed twice",
                target.label
            );
        }
    }
}
