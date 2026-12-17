//! `cargo xtask onboard [--dry-run]`: files the onboarding issues of `.github/onboarding/` in the
//! repository's GitHub tracker, through `gh`. The tracking issue comes from `README.md` there, and
//! each `<slug>.md` becomes one of its sub-issues, in file order, blocked by the issues its
//! `blocked_by` names. Issues whose titles already exist are skipped, so it can be run again. See
//! docs/architecture/tooling.md "Onboarding issues".

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::json::{self, Value};
use crate::onboarding::{ISSUES_DIR, issue_slugs};
use crate::repo;

/// The file holding the tracking issue.
const TRACKING_FILE: &str = "README.md";

/// Every label an onboarding issue may carry: name, colour and description. The triage labels
/// are those of docs/agents/triage-labels.md.
const LABELS: &[(&str, &str, &str)] = &[
    (
        "onboarding",
        "5319e7",
        "Setting up a project made from the template",
    ),
    (
        "needs-triage",
        "d4c5f9",
        "Maintainer needs to evaluate this issue",
    ),
    (
        "needs-info",
        "fbca04",
        "Waiting on reporter for more information",
    ),
    (
        "ready-for-agent",
        "0e8a16",
        "Fully specified, ready for an AFK agent",
    ),
    ("ready-for-human", "1d76db", "Requires human implementation"),
    ("wontfix", "ffffff", "Will not be actioned"),
];

/// One issue to file, read from a file in [`ISSUES_DIR`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueFile {
    /// The file name without `.md`.
    pub slug: String,
    /// The issue title.
    pub title: String,
    /// Label names.
    pub labels: Vec<String>,
    /// Slugs of the issues that block this one.
    pub blocked_by: Vec<String>,
    /// The issue body: the file after its front matter.
    pub body: String,
}

/// An issue to create.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewIssue<'a> {
    /// The title.
    pub title: &'a str,
    /// The body.
    pub body: &'a str,
    /// Label names.
    pub labels: &'a [String],
    /// The parent issue's number, for a sub-issue.
    pub parent: Option<u64>,
    /// The numbers of the issues blocking this one.
    pub blocked_by: Vec<u64>,
}

/// The issue tracker, as `onboard` uses it.
pub trait IssueTracker {
    /// The names of the labels that exist.
    fn labels(&mut self) -> Result<Vec<String>>;
    /// Creates a label.
    fn create_label(&mut self, name: &str, color: &str, description: &str) -> Result<()>;
    /// The number and title of every issue, open or closed.
    fn issues(&mut self) -> Result<Vec<(u64, String)>>;
    /// Creates an issue and returns its number.
    fn create_issue(&mut self, issue: &NewIssue<'_>) -> Result<u64>;
}

/// Splits a comma-separated front matter value.
fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Parses an issue file: front matter between `---` lines (`title`, `labels`, `blocked_by`), then
/// the body.
pub fn parse(slug: &str, text: &str) -> Result<IssueFile> {
    let rest = text
        .strip_prefix("---\n")
        .with_context(|| format!("{slug}: no front matter (a first line of `---`)"))?;
    let (front, body) = rest
        .split_once("\n---\n")
        .with_context(|| format!("{slug}: front matter has no closing `---`"))?;
    let mut issue = IssueFile {
        slug: slug.to_string(),
        title: String::new(),
        labels: Vec::new(),
        blocked_by: Vec::new(),
        body: body.trim_start_matches('\n').to_string(),
    };
    for line in front.lines() {
        let (key, value) = line
            .split_once(':')
            .with_context(|| format!("{slug}: front matter line `{line}` has no `:`"))?;
        let value = value.trim();
        match key.trim() {
            "title" => issue.title = value.to_string(),
            "labels" => issue.labels = list(value),
            "blocked_by" => issue.blocked_by = list(value),
            other => bail!("{slug}: unknown front matter key `{other}`"),
        }
    }
    if issue.title.is_empty() {
        bail!("{slug}: no title");
    }
    for label in &issue.labels {
        if !LABELS.iter().any(|(name, _, _)| name == label) {
            bail!("{slug}: label `{label}` is not in LABELS in crates/xtask/src/onboard.rs");
        }
    }
    Ok(issue)
}

/// Reads the tracking issue and the onboarding issues, in file order, from `root`. Fails if an
/// issue is blocked by one that is not filed before it.
pub fn read(root: &Path) -> Result<(IssueFile, Vec<IssueFile>)> {
    let files = repo::files(root)?;
    let tracking_path = format!("{ISSUES_DIR}{TRACKING_FILE}");
    let tracking = parse("tracking", &repo::read(root, &tracking_path)?)?;
    let mut issues = Vec::new();
    for slug in issue_slugs(&files) {
        let issue = parse(&slug, &repo::read(root, &format!("{ISSUES_DIR}{slug}.md"))?)?;
        for blocker in &issue.blocked_by {
            if !issues.iter().any(|i: &IssueFile| &i.slug == blocker) {
                bail!("{slug} is blocked by `{blocker}`, which is not an issue filed before it");
            }
        }
        issues.push(issue);
    }
    if issues.is_empty() {
        bail!("{ISSUES_DIR} has no issues: onboarding is retired");
    }
    Ok((tracking, issues))
}

/// Files `tracking` and `issues` in `tracker`, creating missing labels first and skipping issues
/// whose titles exist. Returns a line per issue saying what was done.
pub fn file(
    tracker: &mut dyn IssueTracker,
    tracking: &IssueFile,
    issues: &[IssueFile],
) -> Result<Vec<String>> {
    let mut report = Vec::new();
    let existing_labels = tracker.labels()?;
    let mut used: Vec<&String> = tracking.labels.iter().collect();
    used.extend(issues.iter().flat_map(|i| &i.labels));
    for (name, color, description) in LABELS {
        if used.iter().any(|u| u == name) && !existing_labels.iter().any(|l| l == name) {
            tracker.create_label(name, color, description)?;
            report.push(format!("created label {name}"));
        }
    }

    let existing: HashMap<String, u64> = tracker
        .issues()?
        .into_iter()
        .map(|(number, title)| (title, number))
        .collect();
    let mut file_one = |issue: &IssueFile, parent: Option<u64>, blocked_by: Vec<u64>| {
        if let Some(number) = existing.get(&issue.title) {
            report.push(format!("#{number} exists: {}", issue.title));
            return Ok(*number);
        }
        let number = tracker.create_issue(&NewIssue {
            title: &issue.title,
            body: &issue.body,
            labels: &issue.labels,
            parent,
            blocked_by,
        })?;
        report.push(format!("#{number} created: {}", issue.title));
        Ok::<u64, anyhow::Error>(number)
    };

    let parent = file_one(tracking, None, Vec::new())?;
    let mut numbers: HashMap<&str, u64> = HashMap::new();
    for issue in issues {
        let blocked_by = issue
            .blocked_by
            .iter()
            .map(|slug| {
                numbers
                    .get(slug.as_str())
                    .copied()
                    .with_context(|| format!("{}: blocker `{slug}` was not filed", issue.slug))
            })
            .collect::<Result<Vec<_>>>()?;
        let number = file_one(issue, Some(parent), blocked_by)?;
        numbers.insert(&issue.slug, number);
    }
    Ok(report)
}

/// The tracker behind the `gh` command, in the repository at `root`.
pub struct Gh<'a> {
    /// The repository root, where `gh` runs.
    pub root: &'a Path,
}

impl Gh<'_> {
    fn run(&self, args: &[&str]) -> Result<String> {
        let output = Command::new("gh")
            .args(args)
            .current_dir(self.root)
            .output()
            .context("running gh: is the GitHub CLI installed?")?;
        if !output.status.success() {
            bail!(
                "gh {} failed: {}",
                args.first().copied().unwrap_or_default(),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        String::from_utf8(output.stdout).context("gh output is not UTF-8")
    }
}

impl IssueTracker for Gh<'_> {
    fn labels(&mut self) -> Result<Vec<String>> {
        let text = self.run(&["label", "list", "--limit", "1000", "--json", "name"])?;
        Ok(json::parse(&text)?
            .as_array()
            .unwrap_or(&[])
            .iter()
            .filter_map(|l| l.get("name").and_then(Value::as_str).map(str::to_string))
            .collect())
    }

    fn create_label(&mut self, name: &str, color: &str, description: &str) -> Result<()> {
        self.run(&[
            "label",
            "create",
            name,
            "--color",
            color,
            "--description",
            description,
        ])
        .map(|_| ())
    }

    fn issues(&mut self) -> Result<Vec<(u64, String)>> {
        let text = self.run(&[
            "issue",
            "list",
            "--state",
            "all",
            "--limit",
            "1000",
            "--json",
            "number,title",
        ])?;
        let mut found = Vec::new();
        for issue in json::parse(&text)?.as_array().unwrap_or(&[]) {
            let number = match issue.get("number") {
                Some(Value::Number(n)) => n.parse().context("issue number")?,
                _ => bail!("gh issue list: an issue has no number"),
            };
            let title = issue.get("title").and_then(Value::as_str).unwrap_or("");
            found.push((number, title.to_string()));
        }
        Ok(found)
    }

    fn create_issue(&mut self, issue: &NewIssue<'_>) -> Result<u64> {
        let labels = issue.labels.join(",");
        let parent = issue.parent.map(|n| n.to_string());
        let blocked_by = issue
            .blocked_by
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let mut args = vec![
            "issue",
            "create",
            "--title",
            issue.title,
            "--body",
            issue.body,
        ];
        if !labels.is_empty() {
            args.extend(["--label", &labels]);
        }
        if let Some(parent) = &parent {
            args.extend(["--parent", parent]);
        }
        if !blocked_by.is_empty() {
            args.extend(["--blocked-by", &blocked_by]);
        }
        let url = self.run(&args)?;
        issue_number(&url)
    }
}

/// The issue number at the end of the URL `gh issue create` prints.
fn issue_number(url: &str) -> Result<u64> {
    url.trim()
        .rsplit('/')
        .next()
        .and_then(|n| n.parse().ok())
        .with_context(|| format!("gh printed `{}`, not an issue URL", url.trim()))
}

/// A tracker that changes nothing: it knows no labels or issues, and numbers the issues it would
/// create from 1.
#[derive(Debug, Default)]
pub struct DryRun {
    next: u64,
}

impl IssueTracker for DryRun {
    fn labels(&mut self) -> Result<Vec<String>> {
        Ok(Vec::new())
    }

    fn create_label(&mut self, _: &str, _: &str, _: &str) -> Result<()> {
        Ok(())
    }

    fn issues(&mut self) -> Result<Vec<(u64, String)>> {
        Ok(Vec::new())
    }

    fn create_issue(&mut self, issue: &NewIssue<'_>) -> Result<u64> {
        self.next += 1;
        let blocked: Vec<String> = issue.blocked_by.iter().map(|n| format!("#{n}")).collect();
        println!(
            "would create #{} [{}]{}{}: {}",
            self.next,
            issue.labels.join(", "),
            issue
                .parent
                .map(|p| format!(" under #{p}"))
                .unwrap_or_default(),
            if blocked.is_empty() {
                String::new()
            } else {
                format!(" blocked by {}", blocked.join(", "))
            },
            issue.title
        );
        Ok(self.next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    /// An in-memory tracker that records what it is asked to do.
    #[derive(Default)]
    struct Fake {
        labels: Vec<String>,
        issues: Vec<(u64, String)>,
        created: Vec<(u64, String, Option<u64>, Vec<u64>)>,
    }

    impl IssueTracker for Fake {
        fn labels(&mut self) -> Result<Vec<String>> {
            Ok(self.labels.clone())
        }

        fn create_label(&mut self, name: &str, _: &str, _: &str) -> Result<()> {
            self.labels.push(name.to_string());
            Ok(())
        }

        fn issues(&mut self) -> Result<Vec<(u64, String)>> {
            Ok(self.issues.clone())
        }

        fn create_issue(&mut self, issue: &NewIssue<'_>) -> Result<u64> {
            let number = 100 + self.issues.len() as u64;
            self.issues.push((number, issue.title.to_string()));
            self.created.push((
                number,
                issue.title.to_string(),
                issue.parent,
                issue.blocked_by.clone(),
            ));
            Ok(number)
        }
    }

    fn issue(slug: &str, blocked_by: &str) -> Result<IssueFile, Box<dyn Error>> {
        Ok(parse(
            slug,
            &format!(
                "---\ntitle: Do {slug}\nlabels: onboarding, ready-for-human\n\
                 blocked_by: {blocked_by}\n---\n\nBody of {slug}.\n"
            ),
        )?)
    }

    #[test]
    fn test_parse_reads_front_matter_and_body() -> Result<(), Box<dyn Error>> {
        let parsed = issue("02-b", "01-a, 00-z")?;
        assert_eq!(parsed.title, "Do 02-b");
        assert_eq!(parsed.labels, ["onboarding", "ready-for-human"]);
        assert_eq!(parsed.blocked_by, ["01-a", "00-z"]);
        assert_eq!(parsed.body, "Body of 02-b.\n");
        Ok(())
    }

    #[test]
    fn test_parse_rejects_bad_front_matter() {
        assert!(parse("x", "no front matter\n").is_err());
        assert!(parse("x", "---\ntitle: t\n").is_err());
        assert!(parse("x", "---\nlabels: onboarding\n---\n").is_err());
        assert!(parse("x", "---\ntitle: t\ncolour: red\n---\n").is_err());
        assert!(parse("x", "---\ntitle: t\nlabels: bug\n---\n").is_err());
    }

    #[test]
    fn test_file_creates_labels_parent_and_blockers() -> Result<(), Box<dyn Error>> {
        let tracking = issue("tracking", "")?;
        let issues = [issue("01-a", "")?, issue("02-b", "01-a")?];
        let mut fake = Fake {
            labels: vec!["onboarding".into()],
            ..Fake::default()
        };
        file(&mut fake, &tracking, &issues)?;
        assert_eq!(fake.labels, ["onboarding", "ready-for-human"]);
        assert_eq!(
            fake.created,
            [
                (100, "Do tracking".into(), None, vec![]),
                (101, "Do 01-a".into(), Some(100), vec![]),
                (102, "Do 02-b".into(), Some(100), vec![101]),
            ]
        );
        Ok(())
    }

    #[test]
    fn test_file_skips_existing_titles() -> Result<(), Box<dyn Error>> {
        let tracking = issue("tracking", "")?;
        let issues = [issue("01-a", "")?, issue("02-b", "01-a")?];
        let mut fake = Fake {
            issues: vec![(7, "Do tracking".into()), (8, "Do 01-a".into())],
            ..Fake::default()
        };
        let report = file(&mut fake, &tracking, &issues)?;
        assert_eq!(fake.created, [(102, "Do 02-b".into(), Some(7), vec![8])]);
        assert!(
            report.contains(&"#8 exists: Do 01-a".to_string()),
            "{report:?}"
        );
        Ok(())
    }

    #[test]
    fn test_read_rejects_a_blocker_filed_later() -> Result<(), Box<dyn Error>> {
        let tree = crate::repo::testing::TempTree::new()?;
        let front = |blocked: &str| format!("---\ntitle: t{blocked}\nblocked_by: {blocked}\n---\n");
        tree.write(".github/onboarding/README.md", &front(""))?;
        tree.write(".github/onboarding/01-a.md", &front("02-b"))?;
        tree.write(".github/onboarding/02-b.md", &front(""))?;
        let error = read(tree.path()).err().ok_or("accepted")?;
        assert!(format!("{error}").contains("not an issue filed before it"));
        Ok(())
    }

    #[test]
    fn test_issue_number_reads_the_url() -> Result<(), Box<dyn Error>> {
        assert_eq!(issue_number("https://github.com/o/r/issues/42\n")?, 42);
        assert!(issue_number("oops").is_err());
        Ok(())
    }

    #[test]
    fn test_labels_include_the_triage_labels() -> Result<(), Box<dyn Error>> {
        let table =
            std::fs::read_to_string(crate::repo::root().join("docs/agents/triage-labels.md"))?;
        for (name, _, _) in &LABELS[1..] {
            assert!(table.contains(&format!("| `{name}`")), "{name}");
        }
        Ok(())
    }

    #[test]
    fn test_the_repository_issues_parse() -> Result<(), Box<dyn Error>> {
        let (_, issues) = read(&crate::repo::root())?;
        assert!(!issues.is_empty());
        Ok(())
    }
}
