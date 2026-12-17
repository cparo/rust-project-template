//! `cargo xtask version` and `cargo xtask dist [--zip]`: the workspace version, and the folder a
//! release ships for the system it runs on — the release build of the binary crate and the licence
//! notices — zipped with `--zip`. See docs/architecture/releases.md "Release artifacts".

use std::env::consts::{ARCH, EXE_SUFFIX, OS};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::project;

/// The manifest whose `[workspace.package]` version a release carries; every crate inherits it.
const MANIFEST: &str = "Cargo.toml";
/// The table in [`MANIFEST`] holding the version.
const VERSION_TABLE: &str = "[workspace.package]";
/// Where the release folders and zips are written, relative to the repository root.
const DIST_DIR: &str = "target/dist";

/// One system a release ships for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReleaseTarget {
    /// The operating system, as [`std::env::consts::OS`] names it.
    pub os: &'static str,
    /// The processor, as [`std::env::consts::ARCH`] names it.
    pub arch: &'static str,
    /// The Rust target triple, for which the licence notices are collected.
    pub triple: &'static str,
    /// The system's part of the artifact name, such as `macos-arm64`.
    pub label: &'static str,
}

/// The release target built on a host whose system and processor are `os` and `arch`.
fn target_for(targets: &[ReleaseTarget], os: &str, arch: &str) -> Result<ReleaseTarget> {
    targets
        .iter()
        .find(|t| t.os == os && t.arch == arch)
        .copied()
        .with_context(|| {
            format!(
                "no release target for {os} {arch}: crates/xtask/src/project.rs \
                 RELEASE_TARGETS lists {}",
                targets
                    .iter()
                    .map(|t| t.label)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

/// The artifact name, without extension, for `name`, `version` and `target`.
fn artifact_name(name: &str, version: &str, target: &ReleaseTarget) -> String {
    let slug: String = name
        .chars()
        .map(|c| if c.is_whitespace() { '-' } else { c })
        .collect();
    format!("{slug}-{version}-{}", target.label)
}

/// Builds the binary crate in release mode and writes the release folder for this host, under
/// `target/dist/`. Returns its path.
pub fn build(root: &Path) -> Result<PathBuf> {
    let Some(binary) = project::BINARY_CRATE else {
        bail!(
            "crates/xtask/src/project.rs names no BINARY_CRATE: set it to the crate a release \
             ships (onboarding issue 09-release-pipeline)"
        );
    };
    let target = target_for(project::RELEASE_TARGETS, OS, ARCH)?;
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    run(
        Command::new(cargo)
            .args(["build", "--release", "-p", binary])
            .current_dir(root),
        &format!("cargo build --release -p {binary}"),
    )?;
    let name = artifact_name(project::DISPLAY_NAME, &version(root)?, &target);
    let folder = root.join(DIST_DIR).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).with_context(|| format!("removing {}", folder.display()))?;
    }
    crate::notices::write(root, binary, target.triple, &folder)?;
    let executable = format!("{binary}{EXE_SUFFIX}");
    fs::copy(
        root.join("target/release").join(&executable),
        folder.join(&executable),
    )
    .with_context(|| format!("copying {executable}"))?;
    Ok(folder)
}

/// Zips the folder [`build`] wrote, at `folder`, beside it as `<folder name>.zip`, with the
/// system's own tool. Returns the zip's path.
pub fn zip(folder: &Path) -> Result<PathBuf> {
    let dir = folder.parent().context("the folder has no parent")?;
    let name = folder.file_name().context("the folder has no name")?;
    let mut zip_name = name.to_os_string();
    zip_name.push(".zip");
    let zip = dir.join(zip_name);
    if zip.exists() {
        fs::remove_file(&zip).with_context(|| format!("removing {}", zip.display()))?;
    }
    match OS {
        "windows" => {
            // By its full path: a `tar` found by name may be GNU tar, which writes no zips.
            let system = std::env::var_os("SystemRoot").context("SystemRoot is not set")?;
            let tar = Path::new(&system).join("System32").join("tar.exe");
            run(
                Command::new(tar)
                    .args(["--format", "zip", "-cf"])
                    .arg(&zip)
                    .arg("-C")
                    .arg(dir)
                    .arg(name),
                "Windows' tar.exe",
            )?;
        }
        "macos" => run(
            Command::new("ditto")
                .args(["-c", "-k", "--sequesterRsrc", "--keepParent"])
                .arg(folder)
                .arg(&zip),
            "ditto",
        )?,
        _ => run(
            Command::new("zip")
                .args(["-r", "-q"])
                .arg(&zip)
                .arg(name)
                .current_dir(dir),
            "zip",
        )?,
    }
    Ok(zip)
}

/// Runs a command, failing if it does not succeed.
fn run(command: &mut Command, what: &str) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("running {what}"))?;
    if !status.success() {
        bail!("{what} failed");
    }
    Ok(())
}

/// The workspace version, which a release and every crate carry.
pub fn version(root: &Path) -> Result<String> {
    let manifest = fs::read_to_string(root.join(MANIFEST)).context(MANIFEST)?;
    table_version(&manifest, VERSION_TABLE)
}

/// The `version` of the table headed `table` (such as `[workspace.package]`) in a manifest's text.
fn table_version(manifest: &str, table: &str) -> Result<String> {
    let mut in_table = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_table = line == table;
        } else if in_table
            && let Some(rest) = line.strip_prefix("version")
            && let Some(value) = rest.trim_start().strip_prefix('=')
        {
            let value = value.trim().trim_matches('"');
            if !value.is_empty() && value.chars().all(|c| c.is_ascii_digit() || c == '.') {
                return Ok(value.to_string());
            }
            bail!("{MANIFEST}: version `{value}` is not dotted numbers");
        }
    }
    bail!("{MANIFEST} has no {table} version")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    const MAC: ReleaseTarget = ReleaseTarget {
        os: "macos",
        arch: "aarch64",
        triple: "aarch64-apple-darwin",
        label: "macos-arm64",
    };

    #[test]
    fn test_table_version_reads_the_named_table() -> Result<(), Box<dyn Error>> {
        let manifest = "[workspace]\nmembers = [\"crates/*\"]\n\n\
                        [workspace.package]\nversion = \"1.2.3\"\nedition = \"2024\"\n\n\
                        [workspace.dependencies]\nversion = \"9\"\n";
        assert_eq!(table_version(manifest, VERSION_TABLE)?, "1.2.3");
        Ok(())
    }

    #[test]
    fn test_table_version_rejects_missing_or_odd_versions() {
        let t = VERSION_TABLE;
        assert!(table_version("[workspace.package]\nedition = \"2024\"\n", t).is_err());
        assert!(table_version("[package]\nversion = \"1.0.0\"\n", t).is_err());
        assert!(table_version("[workspace.package]\nversion = \"1.0<x>\"\n", t).is_err());
    }

    #[test]
    fn test_version_reads_the_repository_manifest() -> Result<(), Box<dyn Error>> {
        let version = version(&crate::repo::root())?;
        assert_eq!(version.split('.').count(), 3, "{version}");
        Ok(())
    }

    #[test]
    fn test_target_for_finds_the_host_or_fails() -> Result<(), Box<dyn Error>> {
        assert_eq!(target_for(&[MAC], "macos", "aarch64")?, MAC);
        let error = target_for(&[MAC], "linux", "x86_64")
            .err()
            .ok_or("linux accepted")?;
        assert!(format!("{error}").contains("lists macos-arm64"), "{error}");
        Ok(())
    }

    #[test]
    fn test_artifact_name_carries_version_and_platform() {
        assert_eq!(
            artifact_name("Tool", "0.1.0", &MAC),
            "Tool-0.1.0-macos-arm64"
        );
        assert_eq!(
            artifact_name("My Tool", "2.0.0", &MAC),
            "My-Tool-2.0.0-macos-arm64"
        );
    }
}
