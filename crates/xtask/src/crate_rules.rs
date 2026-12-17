//! The crate tiers and dependency rules of `docs/architecture/crates.md` "Dependency rules",
//! checked against `cargo metadata`. The project's own tables are in `project.rs`.

use std::path::Path;

use anyhow::Result;

use crate::metadata::{self, DependencyKind, Package};
use crate::project;
use crate::repo::Problem;

/// The kind of a workspace crate, as in the crate map of `docs/architecture/crates.md`.
// Allowed because a fresh template's crate table (project.rs) uses only `Tooling`: the other
// kinds are for the crates a project adds.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Pure logic: no I/O, no platform code.
    Core,
    /// Files, network, storage, codecs.
    Io,
    /// The only crates with platform-, device- or vendor-specific code.
    Platform,
    /// The user interface.
    Ui,
    /// The executable that wires the others together.
    Binary,
    /// Helpers for tests, usable only as a dev-dependency.
    TestSupport,
    /// Repository tooling, which nothing depends on.
    Tooling,
}

impl Kind {
    /// The position in the tier order, earliest first; `None` for kinds outside it.
    fn tier(self) -> Option<u8> {
        match self {
            Kind::Core => Some(0),
            Kind::Io => Some(1),
            Kind::Platform | Kind::Ui => Some(2),
            Kind::Binary => Some(3),
            Kind::TestSupport | Kind::Tooling => None,
        }
    }

    fn describe(self) -> &'static str {
        match self {
            Kind::Core => "core",
            Kind::Io => "I/O",
            Kind::Platform => "platform",
            Kind::Ui => "UI",
            Kind::Binary => "binary",
            Kind::TestSupport => "test support",
            Kind::Tooling => "tooling",
        }
    }
}

/// What is particular to a crate of [`Kind::Platform`].
#[derive(Debug, Clone, Copy)]
pub struct Platform {
    /// The crate.
    pub name: &'static str,
    /// The target the binary crate depends on it for, as its `Cargo.toml` writes it, such as
    /// `cfg(target_os = "macos")`.
    pub target: &'static str,
    /// Name prefixes of the third-party crates that only platform crates naming them here may
    /// depend on, such as a system's bindings.
    pub bindings: &'static [&'static str],
}

/// The tables the rules are checked against.
#[derive(Debug, Clone, Copy)]
struct Rules<'a> {
    /// Every workspace crate and its kind.
    crates: &'a [(&'a str, Kind)],
    /// Every platform crate.
    platforms: &'a [Platform],
    /// The binary crate, the only one that may depend on a platform crate.
    binary: Option<&'a str>,
    /// The only file of the binary crate that may name a platform crate.
    binary_platform_module: &'a str,
    /// Crates allowed `unsafe` code anywhere.
    unsafe_allowed: &'a [&'a str],
    /// Crates allowed `unsafe` in one module only, and that module's path without `.rs`.
    scoped_unsafe: &'a [(&'a str, &'a str)],
}

impl Rules<'static> {
    /// The project's tables, from `project.rs`.
    fn project() -> Self {
        Self {
            crates: project::CRATES,
            platforms: project::PLATFORMS,
            binary: project::BINARY_CRATE,
            binary_platform_module: project::BINARY_PLATFORM_MODULE,
            unsafe_allowed: project::UNSAFE_ALLOWED,
            scoped_unsafe: project::SCOPED_UNSAFE,
        }
    }
}

impl Rules<'_> {
    fn kind_of(&self, name: &str) -> Option<Kind> {
        self.crates
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, k)| *k)
    }

    fn scoped(&self, name: &str) -> Option<&str> {
        self.scoped_unsafe
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, module)| *module)
    }
}

/// The attribute every crate outside the unsafe tables must carry in its root.
const FORBID_UNSAFE: &str = "#![forbid(unsafe_code)]";
/// The attribute a crate allowed scoped `unsafe` carries in its root instead.
const DENY_UNSAFE: &str = "#![deny(unsafe_code)]";
/// Where the tables live, for messages.
const TABLES: &str = "crates/xtask/src/project.rs";

/// Whether `source` has `word` outside its comments. A word is a run of letters, digits and `_`.
fn names(source: &str, word: &str) -> bool {
    source.lines().any(|line| {
        line.split("//")
            .next()
            .unwrap_or_default()
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|w| w == word)
    })
}

/// Whether `source` has `unsafe` code, or an attribute that stops the lint against it.
fn opts_in_to_unsafe(source: &str) -> bool {
    names(source, "unsafe")
        || source.lines().any(|line| {
            let code = line.split("//").next().unwrap_or_default();
            names(code, "unsafe_code") && ["allow", "expect", "warn"].iter().any(|w| names(code, w))
        })
}

/// Reports each Rust file of `package` that breaks the rules on where `unsafe` code and the names
/// of platform crates may be.
fn check_sources(
    rules: &Rules<'_>,
    package: &Package,
    files: &[String],
    read: &dyn Fn(&str) -> Result<String>,
) -> Result<Vec<Problem>> {
    let mut problems = Vec::new();
    let scoped = rules.scoped(&package.name);
    let is_binary = rules.binary == Some(package.name.as_str());
    if scoped.is_none() && !is_binary {
        return Ok(problems);
    }
    let prefix = format!("{}/", package.dir());
    let module_file = rules.binary_platform_module;
    for file in files {
        let Some(path) = file.strip_prefix(&prefix).filter(|p| p.ends_with(".rs")) else {
            continue;
        };
        if let Some(module) = scoped
            && path != format!("{module}.rs")
            && !path.starts_with(&format!("{module}/"))
            && opts_in_to_unsafe(&read(file)?)
        {
            problems.push(Problem::in_file(
                file,
                format!("only {prefix}{module} may have or allow unsafe code in this crate"),
            ));
        }
        if is_binary && path != module_file {
            let source = read(file)?;
            for platform in rules.platforms.iter().filter(|p| names(&source, p.name)) {
                problems.push(Problem::in_file(
                    file,
                    format!(
                        "names `{}`: only {prefix}{module_file} may name a platform crate \
                         (docs/architecture/crates.md \"Dependency rules\")",
                        platform.name
                    ),
                ));
            }
        }
    }
    Ok(problems)
}

/// Reports every breach of the crate rules in the workspace at `root`.
pub fn check(root: &Path, files: &[String]) -> Result<Vec<Problem>> {
    let packages = metadata::read(root)?;
    let version = crate::dist::version(root)?;
    check_packages(&Rules::project(), &packages, &version, files, &|rel| {
        crate::repo::read(root, rel)
    })
}

/// Reports every breach of `rules` by `packages`. `version` is the workspace version, `files`
/// lists the repository's files and `read` returns one of them.
fn check_packages(
    rules: &Rules<'_>,
    packages: &[Package],
    version: &str,
    files: &[String],
    read: &dyn Fn(&str) -> Result<String>,
) -> Result<Vec<Problem>> {
    let mut problems = Vec::new();
    let mut in_sources = Vec::new();
    for package in packages {
        let mut report = |message: String| {
            problems.push(Problem::in_file(&package.manifest, message));
        };
        let Some(kind) = rules.kind_of(&package.name) else {
            report(format!(
                "crate `{}` is not in the crate table in {TABLES}: add it with its kind from \
                 docs/architecture/crates.md \"Crate map\"",
                package.name
            ));
            continue;
        };

        if package.version != version {
            report(format!(
                "version {} differs from the workspace version {version}: set \
                 `version.workspace = true` (docs/architecture/releases.md \"Versions\")",
                package.version
            ));
        }

        if !rules.unsafe_allowed.contains(&package.name.as_str()) {
            // A scoped crate may also forbid `unsafe` outright, which is stricter.
            let accepted: &[&str] = if rules.scoped(&package.name).is_some() {
                &[DENY_UNSAFE, FORBID_UNSAFE]
            } else {
                &[FORBID_UNSAFE]
            };
            let required = accepted[0];
            let has_attribute = match &package.root_source {
                Some(source) => read(source)?.lines().any(|l| accepted.contains(&l.trim())),
                None => false,
            };
            if !has_attribute {
                report(format!(
                    "crate root must contain `{required}`: only crates {TABLES} allows may \
                     contain unsafe code (docs/architecture/crates.md \"Dependency rules\")"
                ));
            }
        }
        in_sources.extend(check_sources(rules, package, files, read)?);

        for dep in &package.dependencies {
            if dep.third_party {
                let binds = |p: &&Platform| p.bindings.iter().any(|b| dep.name.starts_with(b));
                let owners: Vec<&str> = rules
                    .platforms
                    .iter()
                    .filter(binds)
                    .map(|p| p.name)
                    .collect();
                if !owners.is_empty() && !owners.contains(&package.name.as_str()) {
                    report(format!(
                        "depends on `{}`: only `{}` may",
                        dep.name,
                        owners.join("` and `")
                    ));
                }
                continue;
            }
            let Some(dep_kind) = rules.kind_of(&dep.name) else {
                // Reported as an unlisted crate when that crate itself is checked.
                continue;
            };
            if dep_kind == Kind::TestSupport {
                if dep.kind != DependencyKind::Dev {
                    report(format!(
                        "test support crate `{}` may be used only in [dev-dependencies]",
                        dep.name
                    ));
                }
                continue;
            }
            if let Some(tier) = kind.tier() {
                match dep_kind.tier() {
                    Some(dep_tier) if dep_tier <= tier => {}
                    _ => report(format!(
                        "{} crate depends on {} crate `{}`: a crate may depend only on its own \
                         tier or an earlier one",
                        kind.describe(),
                        dep_kind.describe(),
                        dep.name
                    )),
                }
            }
            if let Some(platform) = rules.platforms.iter().find(|p| p.name == dep.name) {
                match rules.binary {
                    None => report(format!(
                        "depends on `{}`: only the binary crate may, and {TABLES} names none",
                        platform.name
                    )),
                    Some(binary) if package.name != binary => report(format!(
                        "depends on `{}`: only `{binary}` may",
                        platform.name
                    )),
                    Some(_) if dep.target.as_deref() != Some(platform.target) => {
                        report(format!(
                            "depends on `{}` for {}: it must be in \
                             [target.'{}'.dependencies]",
                            platform.name,
                            dep.target.as_deref().unwrap_or("every target"),
                            platform.target
                        ));
                    }
                    Some(_) => {}
                }
            }
            if kind == Kind::Ui && matches!(dep_kind, Kind::Io | Kind::Platform) {
                report(format!(
                    "UI crate depends on {} crate `{}`: it must reach I/O and platform crates \
                     through interfaces the binary crate supplies",
                    dep_kind.describe(),
                    dep.name
                ));
            }
        }
    }
    problems.extend(in_sources);
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::Dependency;
    use std::error::Error;

    const MAC: &str = "macos_platform";
    const WINDOWS: &str = "windows_platform";
    const BINARY: &str = "app";
    const UI: &str = "app_ui";
    const SUPPORT: &str = "test_helpers";

    /// A workspace of every kind, for these tests.
    const RULES: Rules<'static> = Rules {
        crates: &[
            ("model", Kind::Core),
            ("formats", Kind::Core),
            ("ring", Kind::Core),
            ("storage", Kind::Io),
            (MAC, Kind::Platform),
            (WINDOWS, Kind::Platform),
            (UI, Kind::Ui),
            (BINARY, Kind::Binary),
            (SUPPORT, Kind::TestSupport),
            ("xtask", Kind::Tooling),
        ],
        platforms: &[
            Platform {
                name: MAC,
                target: "cfg(target_os = \"macos\")",
                bindings: &["objc2"],
            },
            Platform {
                name: WINDOWS,
                target: "cfg(target_os = \"windows\")",
                bindings: &["windows"],
            },
        ],
        binary: Some(BINARY),
        binary_platform_module: "src/platform.rs",
        unsafe_allowed: &[SUPPORT],
        scoped_unsafe: &[
            ("ring", "src/queue"),
            (MAC, "src/sys"),
            (WINDOWS, "src/sys"),
        ],
    };

    fn dep(name: &str, kind: DependencyKind, third_party: bool) -> Dependency {
        Dependency {
            name: name.into(),
            kind,
            third_party,
            target: None,
        }
    }

    /// The binary crate's dependency on a platform crate, for `target`.
    fn on_platform(name: &str, target: Option<&str>) -> Dependency {
        Dependency {
            target: target.map(str::to_owned),
            ..workspace(name, DependencyKind::Normal)
        }
    }

    fn workspace(name: &str, kind: DependencyKind) -> Dependency {
        dep(name, kind, false)
    }

    fn registry(name: &str) -> Dependency {
        dep(name, DependencyKind::Normal, true)
    }

    /// The workspace version in these tests.
    const VERSION: &str = "0.1.0";

    fn package(name: &str, dependencies: Vec<Dependency>) -> Package {
        Package {
            name: name.into(),
            version: VERSION.into(),
            manifest: format!("crates/{name}/Cargo.toml"),
            root_source: Some(format!("crates/{name}/src/lib.rs")),
            dependencies,
        }
    }

    /// Checks `packages` against [`RULES`] where every crate root forbids `unsafe`; returns the
    /// problem messages.
    fn messages(packages: &[Package]) -> Result<Vec<String>, Box<dyn Error>> {
        let read = |_: &str| Ok(format!("//! Docs.\n\n{FORBID_UNSAFE}\n"));
        Ok(check_packages(&RULES, packages, VERSION, &[], &read)?
            .into_iter()
            .map(|p| p.message)
            .collect())
    }

    fn assert_one(packages: &[Package], needle: &str) -> Result<(), Box<dyn Error>> {
        let found = messages(packages)?;
        if found.len() == 1 && found[0].contains(needle) {
            Ok(())
        } else {
            Err(format!("expected one problem containing {needle:?}, got {found:?}").into())
        }
    }

    #[test]
    fn test_check_packages_accepts_valid_workspace() -> Result<(), Box<dyn Error>> {
        let found = messages(&[
            package(
                "formats",
                vec![
                    registry("thiserror"),
                    workspace("model", DependencyKind::Normal),
                ],
            ),
            package("model", vec![workspace(SUPPORT, DependencyKind::Dev)]),
            package(
                "storage",
                vec![workspace("formats", DependencyKind::Normal)],
            ),
            package(
                MAC,
                vec![
                    registry("objc2-foundation"),
                    workspace("model", DependencyKind::Normal),
                ],
            ),
            package(WINDOWS, vec![registry("windows")]),
            package(
                BINARY,
                vec![
                    on_platform(MAC, Some("cfg(target_os = \"macos\")")),
                    on_platform(WINDOWS, Some("cfg(target_os = \"windows\")")),
                    workspace(UI, DependencyKind::Normal),
                ],
            ),
            package(
                UI,
                vec![workspace("model", DependencyKind::Normal), registry("egui")],
            ),
            package("xtask", vec![registry("anyhow")]),
        ])?;
        assert_eq!(found, Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn test_check_packages_accepts_the_template_workspace() -> Result<(), Box<dyn Error>> {
        let read = |_: &str| Ok(FORBID_UNSAFE.to_string());
        let packages = [package("xtask", vec![registry("anyhow")])];
        let found = check_packages(&Rules::project(), &packages, VERSION, &[], &read)?;
        assert_eq!(found, vec![]);
        Ok(())
    }

    #[test]
    fn test_check_packages_reports_later_tier_dependency() -> Result<(), Box<dyn Error>> {
        assert_one(
            &[package(
                "model",
                vec![workspace("storage", DependencyKind::Normal)],
            )],
            "core crate depends on I/O crate `storage`",
        )?;
        // Dev-dependencies follow the tier order too.
        assert_one(
            &[package("formats", vec![workspace(UI, DependencyKind::Dev)])],
            "depends on UI crate `app_ui`",
        )
    }

    #[test]
    fn test_check_packages_reports_dependency_on_tooling() -> Result<(), Box<dyn Error>> {
        assert_one(
            &[package(
                BINARY,
                vec![workspace("xtask", DependencyKind::Build)],
            )],
            "depends on tooling crate `xtask`",
        )
    }

    #[test]
    fn test_check_packages_reports_platform_bindings_elsewhere() -> Result<(), Box<dyn Error>> {
        assert_one(
            &[package("storage", vec![registry("windows-sys")])],
            "`windows-sys`",
        )?;
        assert_one(
            &[package(UI, vec![registry("objc2-foundation")])],
            "`objc2-foundation`",
        )?;
        // Each platform crate has its own system's bindings only.
        assert_one(
            &[package(MAC, vec![registry("windows")])],
            "only `windows_platform` may",
        )?;
        assert_one(
            &[package(WINDOWS, vec![registry("objc2")])],
            "only `macos_platform` may",
        )
    }

    #[test]
    fn test_check_packages_reports_platform_crate_on_the_other() -> Result<(), Box<dyn Error>> {
        for (from, to) in [(MAC, WINDOWS), (WINDOWS, MAC)] {
            assert_one(
                &[package(from, vec![workspace(to, DependencyKind::Normal)])],
                &format!("depends on `{to}`: only `app` may"),
            )?;
        }
        Ok(())
    }

    #[test]
    fn test_check_packages_reports_platform_crate_without_binary() -> Result<(), Box<dyn Error>> {
        let rules = Rules {
            binary: None,
            ..RULES
        };
        let read = |_: &str| Ok(FORBID_UNSAFE.to_string());
        let packages = [package(
            UI,
            vec![on_platform(MAC, Some("cfg(target_os = \"macos\")"))],
        )];
        let found = check_packages(&rules, &packages, VERSION, &[], &read)?;
        assert!(
            found.iter().any(|p| p.message.contains("names none")),
            "{found:?}"
        );
        Ok(())
    }

    #[test]
    fn test_check_packages_reports_platform_crate_for_another_target() -> Result<(), Box<dyn Error>>
    {
        let binary = |dep| [package(BINARY, vec![dep])];
        assert_one(&binary(on_platform(MAC, None)), "for every target")?;
        assert_one(
            &binary(on_platform(WINDOWS, Some("cfg(target_os = \"macos\")"))),
            "[target.'cfg(target_os = \"windows\")'.dependencies]",
        )
    }

    #[test]
    fn test_check_packages_reports_platform_crate_named_twice() -> Result<(), Box<dyn Error>> {
        let packages = [package(BINARY, vec![])];
        let files: Vec<String> = ["src/main.rs", "src/platform.rs", "tests/cli.rs"]
            .iter()
            .map(|f| format!("crates/app/{f}"))
            .collect();
        let read = |path: &str| {
            Ok(match path {
                "crates/app/src/main.rs" => {
                    format!("{FORBID_UNSAFE}\n// Not macos_platform.\nmod platform;\n")
                }
                _ => format!("{FORBID_UNSAFE}\npub use windows_platform::folders;\n"),
            })
        };
        let found = check_packages(&RULES, &packages, VERSION, &files, &read)?;
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].path, "crates/app/tests/cli.rs");
        assert!(found[0].message.contains("names `windows_platform`"));
        Ok(())
    }

    #[test]
    fn test_check_packages_reports_test_support_outside_dev() -> Result<(), Box<dyn Error>> {
        for kind in [DependencyKind::Normal, DependencyKind::Build] {
            assert_one(
                &[package("model", vec![workspace(SUPPORT, kind)])],
                "only in [dev-dependencies]",
            )?;
        }
        Ok(())
    }

    #[test]
    fn test_check_packages_reports_unlisted_crate() -> Result<(), Box<dyn Error>> {
        assert_one(
            &[package("mystery", vec![])],
            "`mystery` is not in the crate table",
        )
    }

    #[test]
    fn test_check_packages_reports_platform_and_ui_rules() -> Result<(), Box<dyn Error>> {
        // Platform and UI share a tier, so only the two specific rules catch this edge.
        let found = messages(&[package(UI, vec![workspace(MAC, DependencyKind::Normal)])])?;
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].contains("only `app` may"), "{found:?}");
        assert!(
            found[1].contains("UI crate depends on platform crate"),
            "{found:?}"
        );
        assert_one(
            &[package(
                UI,
                vec![workspace("storage", DependencyKind::Normal)],
            )],
            "UI crate depends on I/O crate `storage`",
        )
    }

    #[test]
    fn test_check_packages_reports_version_drift() -> Result<(), Box<dyn Error>> {
        let mut drifted = package("model", vec![]);
        drifted.version = "0.0.0".into();
        assert_one(
            &[drifted],
            "version 0.0.0 differs from the workspace version 0.1.0",
        )
    }

    #[test]
    fn test_check_packages_reports_missing_forbid_unsafe() -> Result<(), Box<dyn Error>> {
        let packages = [
            package("model", vec![]),
            package(SUPPORT, vec![]),
            package(MAC, vec![]),
            package(WINDOWS, vec![]),
        ];
        let read = |_: &str| {
            Ok("#![deny(unsafe_code)]\n// #![forbid(unsafe_code)] in a comment\n".to_string())
        };
        let found = check_packages(&RULES, &packages, VERSION, &[], &read)?;
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].path, "crates/model/Cargo.toml");
        Ok(())
    }

    #[test]
    fn test_check_packages_scoped_unsafe_needs_deny_in_root() -> Result<(), Box<dyn Error>> {
        let packages = [package("ring", vec![])];
        let neither = |_: &str| Ok("//! No attribute.\n".to_string());
        let found = check_packages(&RULES, &packages, VERSION, &[], &neither)?;
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].message.contains(DENY_UNSAFE));
        for attribute in [DENY_UNSAFE, FORBID_UNSAFE] {
            let read = |_: &str| Ok(attribute.to_string());
            assert_eq!(
                check_packages(&RULES, &packages, VERSION, &[], &read)?,
                vec![]
            );
        }
        Ok(())
    }

    #[test]
    fn test_check_packages_scoped_unsafe_only_in_its_module() -> Result<(), Box<dyn Error>> {
        for (name, allowed) in [
            ("ring", "src/queue.rs"),
            (MAC, "src/sys/mod.rs"),
            (WINDOWS, "src/sys.rs"),
            (WINDOWS, "src/sys/timers.rs"),
        ] {
            let packages = [package(name, vec![])];
            let files: Vec<String> = ["src/lib.rs", allowed, "src/system.rs"]
                .iter()
                .map(|f| format!("crates/{name}/{f}"))
                .collect();
            for source in [
                "#![allow(unsafe_code)]",
                "#[allow(unsafe_code, dead_code)]",
                "#[expect(unsafe_code)]",
                "    let x = unsafe { f() };",
            ] {
                let read = |path: &str| {
                    Ok(if path.ends_with("src/lib.rs") {
                        format!("//! The only `unsafe` code is elsewhere.\n{DENY_UNSAFE}\n")
                    } else {
                        format!("//! A module.\n{source}\n")
                    })
                };
                let found = check_packages(&RULES, &packages, VERSION, &files, &read)?;
                assert_eq!(found.len(), 1, "{source}: {found:?}");
                assert_eq!(found[0].path, format!("crates/{name}/src/system.rs"));
            }
        }
        Ok(())
    }
}
