//! `cargo xtask pr-check`: a pull request description must name every changed file of
//! `crates/xtask` and every existing test it modifies or removes. The rule is in
//! docs/architecture/tooling.md "Pull request checks".
//!
//! The description is untrusted input (any pull request author writes it): it is only searched
//! for headings and path names, never run or interpolated.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::json::{self, Value};
use crate::markdown;
use crate::repo::Problem;

/// The directory whose every change must be named.
const XTASK_DIR: &str = "crates/xtask/";

/// The description section naming changed xtask files.
pub const XTASK_SECTION: &str = "xtask changes";

/// The description section naming modified or removed existing tests.
pub const TEST_SECTION: &str = "Test changes";

/// The line that starts a Rust file's unit test module (CLAUDE.md, "Testing").
const TEST_MODULE: &str = "#[cfg(test)]";

/// What `pr-check` compares: two revisions and the pull request description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequest {
    /// The revision the pull request merges into.
    pub base: String,
    /// The pull request's last commit.
    pub head: String,
    /// The description, Markdown.
    pub body: String,
}

/// Reads a GitHub `pull_request` event payload (the file `$GITHUB_EVENT_PATH` names).
pub fn from_event(text: &str) -> Result<PullRequest> {
    let event = json::parse(text).context("the event file is not JSON")?;
    let pr = event
        .get("pull_request")
        .context("the event has no pull_request: run pr-check on pull_request events only")?;
    let sha = |side: &str| -> Result<String> {
        pr.get(side)
            .and_then(|s| s.get("sha"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .with_context(|| format!("the event has no pull_request.{side}.sha"))
    };
    Ok(PullRequest {
        base: sha("base")?,
        head: sha("head")?,
        // A pull request with no description has a null body.
        body: pr
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
    })
}

/// Read access to the repository's history, as `pr-check` uses it.
pub trait History {
    /// The best common ancestor of two revisions.
    fn merge_base(&self, a: &str, b: &str) -> Result<String>;
    /// `git diff --name-status -z -M` between two revisions.
    fn name_status(&self, base: &str, head: &str) -> Result<String>;
    /// `git diff -U0` between one file at `base` and one at `head`.
    fn diff(&self, base: &str, old: &str, head: &str, new: &str) -> Result<String>;
    /// The contents of a file at a revision.
    fn file_at(&self, rev: &str, path: &str) -> Result<String>;
}

/// The history of the git repository at a root.
pub struct Git<'a> {
    /// The repository root, where `git` runs.
    pub root: &'a Path,
}

impl Git<'_> {
    fn run(&self, args: &[&str]) -> Result<String> {
        let output = Command::new("git")
            .args(args)
            .current_dir(self.root)
            .output()
            .context("running git")?;
        if !output.status.success() {
            bail!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

/// Options that keep `git diff` output plain whatever the user's configuration.
const PLAIN_DIFF: &[&str] = &["diff", "--no-color", "--no-ext-diff", "--no-textconv"];

impl History for Git<'_> {
    fn merge_base(&self, a: &str, b: &str) -> Result<String> {
        Ok(self.run(&["merge-base", a, b])?.trim().to_string())
    }

    fn name_status(&self, base: &str, head: &str) -> Result<String> {
        let mut args = PLAIN_DIFF.to_vec();
        args.extend(["--name-status", "-z", "-M", base, head]);
        self.run(&args)
    }

    fn diff(&self, base: &str, old: &str, head: &str, new: &str) -> Result<String> {
        let mut args = PLAIN_DIFF.to_vec();
        let (old, new) = (format!("{base}:{old}"), format!("{head}:{new}"));
        args.extend(["-U0", &old, &new]);
        self.run(&args)
    }

    fn file_at(&self, rev: &str, path: &str) -> Result<String> {
        self.run(&["cat-file", "blob", &format!("{rev}:{path}")])
    }
}

/// One file's change between two revisions.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Change {
    Added(String),
    Modified(String),
    Deleted(String),
    /// Renamed or copied, possibly with edits.
    Renamed {
        from: String,
        to: String,
    },
}

/// Parses `git diff --name-status -z` output.
fn parse_name_status(text: &str) -> Result<Vec<Change>> {
    let mut fields = text.split('\0').filter(|f| !f.is_empty());
    let mut changes = Vec::new();
    while let Some(status) = fields.next() {
        let mut path = || {
            fields
                .next()
                .map(str::to_string)
                .with_context(|| format!("git diff status `{status}` has no path"))
        };
        changes.push(match status.chars().next() {
            Some('A') => Change::Added(path()?),
            Some('M' | 'T') => Change::Modified(path()?),
            Some('D') => Change::Deleted(path()?),
            Some('R' | 'C') => Change::Renamed {
                from: path()?,
                to: path()?,
            },
            _ => bail!("unexpected git diff status `{status}`"),
        });
    }
    Ok(changes)
}

/// The old-side range of a `-U0` hunk header (`@@ -start[,count] +… @@`) as (start, count). A
/// count of 0 means lines were only inserted, after line `start`.
fn hunk_old_range(header: &str) -> Option<(usize, usize)> {
    let old = header.strip_prefix("@@ -")?.split(' ').next()?;
    match old.split_once(',') {
        Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
        None => Some((old.parse().ok()?, 1)),
    }
}

/// The 1-based line where a Rust file's unit test module starts, if it has one.
fn test_module_start(text: &str) -> Option<usize> {
    text.lines()
        .position(|line| line.starts_with(TEST_MODULE))
        .map(|index| index + 1)
}

/// Whether a `-U0` diff deletes or changes any old line from `first` onwards.
fn touches_lines_from(diff: &str, first: usize) -> bool {
    diff.lines()
        .filter_map(hunk_old_range)
        .any(|(start, count)| count > 0 && start + count > first)
}

/// Whether `path` is in a `tests/` directory: an integration test or its fixtures.
fn in_tests_dir(path: &str) -> bool {
    path.starts_with("tests/") || path.contains("/tests/")
}

/// The files whose existing test code the change modifies or removes, by their path at `base`.
fn changed_tests(
    history: &dyn History,
    base: &str,
    head: &str,
    changes: &[Change],
) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for change in changes {
        let (old, new) = match change {
            Change::Added(_) => continue,
            Change::Modified(path) => (path, Some(path)),
            Change::Deleted(path) => (path, None),
            Change::Renamed { from, to } => (from, Some(to)),
        };
        let flagged = if in_tests_dir(old) {
            true
        } else if !old.ends_with(".rs") {
            false
        } else if let Some(start) = test_module_start(&history.file_at(base, old)?) {
            match new {
                None => true,
                Some(new) => touches_lines_from(&history.diff(base, old, head, new)?, start),
            }
        } else {
            false
        };
        if flagged {
            found.push(old.clone());
        }
    }
    Ok(found)
}

/// The changed paths under `crates/xtask/`, old and new.
fn changed_xtask_files(changes: &[Change]) -> Vec<String> {
    changes
        .iter()
        .flat_map(|change| match change {
            Change::Added(p) | Change::Modified(p) | Change::Deleted(p) => vec![p],
            Change::Renamed { from, to } => vec![from, to],
        })
        .filter(|p| p.starts_with(XTASK_DIR))
        .cloned()
        .collect()
}

/// Removes HTML comments, which GitHub does not render, so that template guidance counts for
/// nothing.
fn without_comments(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        match rest[start..].find("-->") {
            Some(end) => rest = &rest[start + end + 3..],
            None => rest = "",
        }
    }
    out.push_str(rest);
    out
}

/// The text of the level-2 section titled `title` (case ignored), up to the next heading of
/// level 1 or 2, or `None` if the body has no such section.
fn section(body: &str, title: &str) -> Option<String> {
    let headings = markdown::headings(body);
    let index = headings
        .iter()
        .position(|h| h.level == 2 && h.title.eq_ignore_ascii_case(title))?;
    let first = headings[index].line;
    let end = headings[index + 1..]
        .iter()
        .find(|h| h.level <= 2)
        .map_or(usize::MAX, |h| h.line);
    Some(
        body.lines()
            .enumerate()
            .filter(|(i, _)| *i + 1 > first && *i + 1 < end)
            .map(|(_, line)| format!("{line}\n"))
            .collect(),
    )
}

/// Whether `text` names `path` as a whole path, not as part of a longer one.
fn names(text: &str, path: &str) -> bool {
    let is_path_char = |c: char| c.is_alphanumeric() || "_-/.".contains(c);
    text.match_indices(path).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let mut after = text[at + path.len()..].chars();
        let next = after.next();
        // A full stop ending a sentence is not part of the path.
        let ends_sentence = next == Some('.') && !after.next().is_some_and(is_path_char);
        !before.is_some_and(is_path_char) && (!next.is_some_and(is_path_char) || ends_sentence)
    })
}

/// Reports every flagged path the description's section `title` does not name.
fn check_section(body: &str, title: &str, paths: &[String], what: &str) -> Vec<Problem> {
    const WHERE: &str = "pull request description";
    if paths.is_empty() {
        return Vec::new();
    }
    let Some(text) = section(body, title) else {
        return vec![Problem::in_file(
            WHERE,
            format!(
                "has no `## {title}` section, needed to name {} {what}: {}",
                paths.len(),
                paths.join(", ")
            ),
        )];
    };
    paths
        .iter()
        .filter(|path| !names(&text, path))
        .map(|path| Problem::in_file(path, format!("{what}; name it under `## {title}`")))
        .collect()
}

/// Checks that the pull request's description names every changed xtask file and every
/// existing test the pull request modifies or removes.
pub fn check(history: &dyn History, pr: &PullRequest) -> Result<Vec<Problem>> {
    for rev in [&pr.base, &pr.head] {
        if rev.starts_with('-') {
            bail!("`{rev}` is not a revision");
        }
    }
    let base = history.merge_base(&pr.base, &pr.head)?;
    let changes = parse_name_status(&history.name_status(&base, &pr.head)?)?;
    let body = without_comments(&pr.body);
    let mut problems = check_section(
        &body,
        XTASK_SECTION,
        &changed_xtask_files(&changes),
        "changed xtask file(s)",
    );
    problems.extend(check_section(
        &body,
        TEST_SECTION,
        &changed_tests(history, &base, &pr.head, &changes)?,
        "existing test(s) modified or removed",
    ));
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::error::Error;

    type TestResult = Result<(), Box<dyn Error>>;

    /// An in-memory history: files at `base` and diffs keyed by (old path, new path).
    #[derive(Default)]
    struct Fake {
        name_status: String,
        files: HashMap<String, String>,
        diffs: HashMap<(String, String), String>,
    }

    impl Fake {
        fn change(mut self, fields: &[&str]) -> Self {
            for field in fields {
                self.name_status.push_str(field);
                self.name_status.push('\0');
            }
            self
        }

        fn file(mut self, path: &str, text: &str) -> Self {
            self.files.insert(path.into(), text.into());
            self
        }

        fn diff(mut self, old: &str, new: &str, diff: &str) -> Self {
            self.diffs.insert((old.into(), new.into()), diff.into());
            self
        }
    }

    impl History for Fake {
        fn merge_base(&self, a: &str, _b: &str) -> Result<String> {
            Ok(a.to_string())
        }
        fn name_status(&self, _base: &str, _head: &str) -> Result<String> {
            Ok(self.name_status.clone())
        }
        fn diff(&self, _base: &str, old: &str, _head: &str, new: &str) -> Result<String> {
            self.diffs
                .get(&(old.to_string(), new.to_string()))
                .cloned()
                .context("no such diff")
        }
        fn file_at(&self, _rev: &str, path: &str) -> Result<String> {
            self.files.get(path).cloned().context("no such file")
        }
    }

    fn pr(body: &str) -> PullRequest {
        PullRequest {
            base: "base".into(),
            head: "head".into(),
            body: body.into(),
        }
    }

    /// A source file whose test module starts on line 4.
    const LIB: &str =
        "fn a() {}\nfn b() {}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n";

    fn paths(problems: &[Problem]) -> Vec<&str> {
        problems.iter().map(|p| p.path.as_str()).collect()
    }

    #[test]
    fn test_hunk_old_range_reads_count_forms() {
        assert_eq!(hunk_old_range("@@ -12,0 +13,2 @@ fn x"), Some((12, 0)));
        assert_eq!(hunk_old_range("@@ -7 +7 @@"), Some((7, 1)));
        assert_eq!(hunk_old_range("@@ -3,4 +3 @@"), Some((3, 4)));
        assert_eq!(hunk_old_range("+@@ -3,4 +3 @@"), None);
    }

    #[test]
    fn test_parse_name_status_reads_every_kind() -> TestResult {
        let text = "A\0new.rs\0M\0a b.rs\0D\0gone.rs\0R087\0old.rs\0moved.rs\0";
        assert_eq!(
            parse_name_status(text)?,
            vec![
                Change::Added("new.rs".into()),
                Change::Modified("a b.rs".into()),
                Change::Deleted("gone.rs".into()),
                Change::Renamed {
                    from: "old.rs".into(),
                    to: "moved.rs".into()
                },
            ]
        );
        assert!(parse_name_status("R100\0only-one\0").is_err());
        Ok(())
    }

    #[test]
    fn test_changed_tests_flags_deletion_inside_test_module() -> TestResult {
        let fake = Fake::default()
            .change(&["M", "src/lib.rs"])
            .file("src/lib.rs", LIB)
            .diff(
                "src/lib.rs",
                "src/lib.rs",
                "@@ -7 +6,0 @@\n-    fn t() {}\n",
            );
        let changes = parse_name_status(&fake.name_status)?;
        assert_eq!(
            changed_tests(&fake, "b", "h", &changes)?,
            vec!["src/lib.rs"]
        );
        Ok(())
    }

    #[test]
    fn test_changed_tests_ignores_insertion_inside_test_module() -> TestResult {
        let fake = Fake::default()
            .change(&["M", "src/lib.rs"])
            .file("src/lib.rs", LIB)
            .diff(
                "src/lib.rs",
                "src/lib.rs",
                "@@ -7,0 +8,2 @@\n+    #[test]\n+    fn u() {}\n",
            );
        let changes = parse_name_status(&fake.name_status)?;
        assert!(changed_tests(&fake, "b", "h", &changes)?.is_empty());
        Ok(())
    }

    #[test]
    fn test_changed_tests_ignores_change_above_test_module() -> TestResult {
        let fake = Fake::default()
            .change(&["M", "src/lib.rs"])
            .file("src/lib.rs", LIB)
            .diff(
                "src/lib.rs",
                "src/lib.rs",
                "@@ -1,3 +1 @@\n-fn a() {}\n-fn b() {}\n-\n+fn c() {}\n",
            );
        let changes = parse_name_status(&fake.name_status)?;
        assert!(changed_tests(&fake, "b", "h", &changes)?.is_empty());
        Ok(())
    }

    #[test]
    fn test_changed_tests_flags_deleted_or_renamed_source_with_tests() -> TestResult {
        let fake = Fake::default()
            .change(&["D", "src/lib.rs", "R090", "src/x.rs", "src/y.rs"])
            .file("src/lib.rs", LIB)
            .file("src/x.rs", LIB)
            .diff(
                "src/x.rs",
                "src/y.rs",
                "@@ -4 +4 @@\n-#[cfg(test)]\n+#[cfg(any())]\n",
            );
        let changes = parse_name_status(&fake.name_status)?;
        assert_eq!(
            changed_tests(&fake, "b", "h", &changes)?,
            vec!["src/lib.rs", "src/x.rs"]
        );
        Ok(())
    }

    #[test]
    fn test_changed_tests_flags_tests_dir_unless_added() -> TestResult {
        let fake = Fake::default().change(&[
            "A",
            "tests/new.rs",
            "M",
            "tests/a.rs",
            "D",
            "crates/c/tests/b.rs",
            "R100",
            "tests/fixtures/x.txt",
            "tests/fixtures/y.txt",
            "M",
            "docs/notes.md",
        ]);
        let changes = parse_name_status(&fake.name_status)?;
        assert_eq!(
            changed_tests(&fake, "b", "h", &changes)?,
            vec!["tests/a.rs", "crates/c/tests/b.rs", "tests/fixtures/x.txt"]
        );
        Ok(())
    }

    #[test]
    fn test_changed_xtask_files_includes_renames_out() -> TestResult {
        let changes = parse_name_status(
            "M\0crates/xtask/src/main.rs\0R100\0crates/xtask/src/a.rs\0crates/other/a.rs\0\
             A\0crates/xtask/src/new.rs\0M\0crates/xtaskish/x.rs\0",
        )?;
        assert_eq!(
            changed_xtask_files(&changes),
            vec![
                "crates/xtask/src/main.rs",
                "crates/xtask/src/a.rs",
                "crates/xtask/src/new.rs"
            ]
        );
        Ok(())
    }

    #[test]
    fn test_section_ends_at_next_level_two_heading() {
        let body = "## Test changes\n- a.rs\n### Detail\nb.rs\n## Other\nc.rs\n";
        assert_eq!(
            section(body, "test changes").as_deref(),
            Some("- a.rs\n### Detail\nb.rs\n")
        );
        assert_eq!(section(body, "xtask changes"), None);
    }

    #[test]
    fn test_names_matches_whole_paths_only() {
        assert!(names("- `src/lib.rs`: dropped a case", "src/lib.rs"));
        assert!(names("Edited src/lib.rs.", "src/lib.rs"));
        assert!(!names("crates/a/src/lib.rs", "src/lib.rs"));
        assert!(!names("src/lib.rs.bak", "src/lib.rs"));
    }

    #[test]
    fn test_check_reports_missing_section() -> TestResult {
        let fake = Fake::default()
            .change(&["M", "crates/xtask/src/main.rs"])
            .file("crates/xtask/src/main.rs", LIB)
            .diff(
                "crates/xtask/src/main.rs",
                "crates/xtask/src/main.rs",
                "@@ -1 +1 @@\n",
            );
        let problems = check(&fake, &pr("## Summary\ncrates/xtask/src/main.rs\n"))?;
        assert_eq!(paths(&problems), vec!["pull request description"]);
        Ok(())
    }

    #[test]
    fn test_check_reports_unnamed_path() -> TestResult {
        let fake = Fake::default()
            .change(&[
                "M",
                "crates/xtask/src/main.rs",
                "M",
                "crates/xtask/src/json.rs",
            ])
            .file("crates/xtask/src/main.rs", "")
            .file("crates/xtask/src/json.rs", "");
        let body =
            "## xtask changes\n- crates/xtask/src/main.rs\n<!-- crates/xtask/src/json.rs -->\n";
        let problems = check(&fake, &pr(body))?;
        assert_eq!(paths(&problems), vec!["crates/xtask/src/json.rs"]);
        Ok(())
    }

    #[test]
    fn test_check_passes_when_all_named() -> TestResult {
        let fake = Fake::default()
            .change(&["M", "crates/xtask/src/main.rs", "M", "tests/a.rs"])
            .file("crates/xtask/src/main.rs", "fn main() {}\n");
        let body = "## xtask changes\ncrates/xtask/src/main.rs\n\n## Test changes\ntests/a.rs\n";
        assert!(check(&fake, &pr(body))?.is_empty());
        assert!(check(&Fake::default(), &pr(""))?.is_empty());
        Ok(())
    }

    #[test]
    fn test_check_rejects_option_like_revision() {
        let mut request = pr("");
        request.base = "--output=x".into();
        assert!(check(&Fake::default(), &request).is_err());
    }

    #[test]
    fn test_from_event_reads_shas_and_body() -> TestResult {
        let event = r#"{"pull_request":{"body":"hi","base":{"sha":"b1"},"head":{"sha":"h1"}}}"#;
        let pr = from_event(event)?;
        assert_eq!((pr.base.as_str(), pr.head.as_str()), ("b1", "h1"));
        assert_eq!(pr.body, "hi");
        Ok(())
    }

    #[test]
    fn test_from_event_treats_null_or_missing_body_as_empty() -> TestResult {
        let null = r#"{"pull_request":{"body":null,"base":{"sha":"b"},"head":{"sha":"h"}}}"#;
        assert_eq!(from_event(null)?.body, "");
        let missing = r#"{"pull_request":{"base":{"sha":"b"},"head":{"sha":"h"}}}"#;
        assert_eq!(from_event(missing)?.body, "");
        assert!(from_event(r#"{"push":{}}"#).is_err());
        Ok(())
    }
}
