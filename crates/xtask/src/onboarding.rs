//! Onboarding markers: the placeholders a project made from the template fills in, each owned by
//! an onboarding issue in `.github/onboarding/`. `cargo xtask onboarding-status` lists them, and
//! `cargo xtask check` tolerates them only while that directory exists. See
//! docs/architecture/tooling.md "Onboarding markers".

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;

use crate::citations::without_test_module;
use crate::repo::{self, Problem};

/// The directory of onboarding issue bodies, one `<slug>.md` per issue.
pub const ISSUES_DIR: &str = ".github/onboarding/";
/// The text every marker carries before its slug.
const KEY: &str = "onboarding:";
/// What may come just before [`KEY`] in a marker: a Markdown comment, or a code `TODO`.
const OPENERS: &[&str] = &["<!-- ", "TODO("];

/// One marker found in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    /// The owning issue's slug, such as `01-identity`.
    pub slug: String,
    /// The file, relative to the root.
    pub path: String,
    /// 1-based line number.
    pub line: usize,
}

/// Whether `slug` has the shape of an issue slug: two digits, a hyphen, then lowercase letters,
/// digits and hyphens.
fn is_slug(slug: &str) -> bool {
    let bytes = slug.as_bytes();
    bytes.len() > 3
        && bytes[..2].iter().all(u8::is_ascii_digit)
        && bytes[2] == b'-'
        && bytes[3..]
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// The markers in `text`, the contents of `path`.
fn markers_in(path: &str, text: &str) -> Vec<Marker> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for (start, _) in line.match_indices(KEY) {
            let before = &line[..start];
            if !OPENERS.iter().any(|o| before.ends_with(o)) {
                continue;
            }
            let after = &line[start + KEY.len()..];
            let end = after
                .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
                .unwrap_or(after.len());
            let slug = &after[..end];
            if is_slug(slug) {
                found.push(Marker {
                    slug: slug.to_string(),
                    path: path.to_string(),
                    line: index + 1,
                });
            }
        }
    }
    found
}

/// Every marker in `files`, outside the issue bodies themselves and Rust test modules, in file
/// order.
pub fn scan(root: &Path, files: &[String]) -> Result<Vec<Marker>> {
    let mut found = Vec::new();
    for path in files {
        if path.starts_with(ISSUES_DIR) {
            continue;
        }
        // Binary files are not text, and hold no markers.
        let Ok(text) = repo::read(root, path) else {
            continue;
        };
        let scanned = if path.ends_with(".rs") {
            without_test_module(&text)
        } else {
            &text
        };
        found.extend(markers_in(path, scanned));
    }
    Ok(found)
}

/// The slugs of the onboarding issues in `files`.
pub fn issue_slugs(files: &[String]) -> Vec<String> {
    files
        .iter()
        .filter_map(|f| f.strip_prefix(ISSUES_DIR)?.strip_suffix(".md"))
        .filter(|name| is_slug(name))
        .map(str::to_string)
        .collect()
}

/// Reports markers that are not allowed: any marker once onboarding is retired (no issue bodies
/// remain), and while it runs, any marker whose slug names no issue.
pub fn check(root: &Path, files: &[String]) -> Result<Vec<Problem>> {
    let slugs = issue_slugs(files);
    Ok(scan(root, files)?
        .into_iter()
        .filter_map(|m| {
            let message = if slugs.is_empty() {
                format!(
                    "onboarding marker `{}` is left after onboarding was retired: fill it in \
                     and remove the marker",
                    m.slug
                )
            } else if !slugs.contains(&m.slug) {
                format!(
                    "onboarding marker names `{}`, which is not an issue in {ISSUES_DIR}",
                    m.slug
                )
            } else {
                return None;
            };
            Some(Problem::at(&m.path, m.line, message))
        })
        .collect())
}

/// The status report: the markers left, grouped by slug, limited to `only` if given.
pub fn status(root: &Path, files: &[String], only: Option<&str>) -> Result<String> {
    let mut by_slug: BTreeMap<String, Vec<Marker>> = BTreeMap::new();
    for slug in issue_slugs(files) {
        by_slug.entry(slug).or_default();
    }
    for marker in scan(root, files)? {
        by_slug.entry(marker.slug.clone()).or_default().push(marker);
    }
    if let Some(only) = only {
        by_slug.retain(|slug, _| slug == only);
        if by_slug.is_empty() {
            return Ok(format!("{only}: no markers left\n"));
        }
    }
    let mut out = String::new();
    let mut left = 0;
    for (slug, markers) in &by_slug {
        if markers.is_empty() {
            out.push_str(&format!("{slug}: no markers left\n"));
            continue;
        }
        out.push_str(&format!("{slug}: {} marker(s)\n", markers.len()));
        for m in markers {
            out.push_str(&format!("  {}:{}\n", m.path, m.line));
        }
        left += markers.len();
    }
    if only.is_none() {
        out.push_str(&format!("{left} marker(s) left\n"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::testing::TempTree;
    use std::error::Error;

    #[test]
    fn test_markers_in_finds_both_forms() {
        let text = "# Title\n<!-- onboarding:01-identity — the name -->\n\
                    // TODO(onboarding:05-crate-layout): tiers\n\
                    # TODO(onboarding:04-platforms-toolchain): OS list\n";
        let slugs: Vec<_> = markers_in("f", text)
            .into_iter()
            .map(|m| (m.slug, m.line))
            .collect();
        assert_eq!(
            slugs,
            [
                ("01-identity".to_string(), 2),
                ("05-crate-layout".to_string(), 3),
                ("04-platforms-toolchain".to_string(), 4),
            ]
        );
    }

    #[test]
    fn test_markers_in_ignores_mentions_of_the_convention() {
        let text = "Write `<!-- onboarding:<slug> -->` or `TODO(onboarding:<slug>)`.\n\
                    The onboarding:01-identity issue, not a marker.\n\
                    <!-- onboarding:identity -->\n";
        assert_eq!(markers_in("f", text), vec![]);
    }

    fn tree() -> Result<TempTree, Box<dyn Error>> {
        let tree = TempTree::new()?;
        tree.write(
            ".github/onboarding/01-identity.md",
            "<!-- onboarding:01-identity -->\n",
        )?;
        tree.write(".github/onboarding/02-brief.md", "body\n")?;
        tree.write("README.md", "# <!-- onboarding:01-identity -->\n")?;
        tree.write(
            "src/lib.rs",
            "// TODO(onboarding:02-brief): x\n\n#[cfg(test)]\n// TODO(onboarding:01-identity)\n",
        )?;
        Ok(tree)
    }

    #[test]
    fn test_check_accepts_known_markers_while_onboarding() -> Result<(), Box<dyn Error>> {
        let tree = tree()?;
        let files = repo::files(tree.path())?;
        assert_eq!(check(tree.path(), &files)?, vec![]);
        tree.write("docs/x.md", "<!-- onboarding:09-unknown -->\n")?;
        let files = repo::files(tree.path())?;
        let problems = check(tree.path(), &files)?;
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].message.contains("not an issue"));
        Ok(())
    }

    #[test]
    fn test_check_rejects_every_marker_once_retired() -> Result<(), Box<dyn Error>> {
        let tree = tree()?;
        let files: Vec<String> = repo::files(tree.path())?
            .into_iter()
            .filter(|f| !f.starts_with(ISSUES_DIR))
            .collect();
        let problems = check(tree.path(), &files)?;
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems.iter().all(|p| p.message.contains("retired")));
        Ok(())
    }

    #[test]
    fn test_status_groups_by_slug() -> Result<(), Box<dyn Error>> {
        let tree = tree()?;
        let files = repo::files(tree.path())?;
        let all = status(tree.path(), &files, None)?;
        assert_eq!(
            all,
            "01-identity: 1 marker(s)\n  README.md:1\n\
             02-brief: 1 marker(s)\n  src/lib.rs:1\n\
             2 marker(s) left\n"
        );
        assert_eq!(
            status(tree.path(), &files, Some("02-brief"))?,
            "02-brief: 1 marker(s)\n  src/lib.rs:1\n"
        );
        assert_eq!(
            status(tree.path(), &files, Some("07-none"))?,
            "07-none: no markers left\n"
        );
        Ok(())
    }
}
