//! Fix-commit patch parsing.

use std::sync::LazyLock;

use chrono::DateTime;
use regex::Regex;

static DIFF_GIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^diff --git a/(.*) b/(.*)$").expect("valid diff regex"));
static TEST_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(^|/)(tests?|__tests__|spec|specs)/|(^|/)(test_[^/]+|conftest\.py)$|\.(test|spec)\.[^/]+$",
    )
    .expect("valid test path regex")
});
static LOCK_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(^|/)(package-lock\.json|pnpm-lock\.yaml|yarn\.lock|npm-shrinkwrap\.json|poetry\.lock|uv\.lock|Pipfile\.lock|Cargo\.lock|composer\.lock|Gemfile\.lock|go\.sum|flake\.lock)$|\.lock$",
    )
    .expect("valid lock path regex")
});
static TEST_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\b(?:it|test|describe)\s*\(\s*['\"`]([^'\"`]+)['\"`]"#)
        .expect("valid test name regex")
});
static PYTHON_TEST_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bdef\s+(test_[A-Za-z0-9_]+)\s*\(").expect("valid python test regex")
});
static PATCH_PREFIX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\[PATCH\]\s*").expect("valid patch prefix regex"));
static EMAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*<[^>]+>\s*$").expect("valid email regex"));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileCategory {
    Source,
    Test,
    Lock,
}

impl FileCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Source => "Source",
            Self::Test => "Tests",
            Self::Lock => "Lockfiles",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: String,
    pub added: usize,
    pub removed: usize,
}

impl ChangedFile {
    pub fn category(&self) -> FileCategory {
        if TEST_PATH_RE.is_match(&self.path) {
            FileCategory::Test
        } else if LOCK_PATH_RE.is_match(&self.path) {
            FileCategory::Lock
        } else {
            FileCategory::Source
        }
    }

    pub fn total(&self) -> usize {
        self.added + self.removed
    }
}

#[derive(Debug, Clone, Default)]
pub struct CommitEvidence {
    pub sha: String,
    pub fetched: bool,
    pub subject: String,
    pub author: String,
    pub date: String,
    pub files: Vec<ChangedFile>,
    pub patch: String,
}

impl CommitEvidence {
    pub fn new(sha: impl Into<String>) -> Self {
        Self {
            sha: sha.into(),
            ..Self::default()
        }
    }

    pub fn short_sha(&self) -> &str {
        &self.sha[..self.sha.len().min(7)]
    }

    pub fn added(&self) -> usize {
        self.files.iter().map(|file| file.added).sum()
    }

    pub fn removed(&self) -> usize {
        self.files.iter().map(|file| file.removed).sum()
    }

    pub fn files_in(&self, category: FileCategory) -> Vec<&ChangedFile> {
        let mut files: Vec<&ChangedFile> = self
            .files
            .iter()
            .filter(|file| file.category() == category)
            .collect();
        files.sort_by(|left, right| {
            right
                .total()
                .cmp(&left.total())
                .then_with(|| left.path.cmp(&right.path))
        });
        files
    }
}

fn header_field<'a>(patch: &'a str, name: &str) -> Option<&'a str> {
    let prefix = format!("{name}: ");
    patch
        .lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .map(str::trim)
}

/// Decode the Q-encoded RFC 2047 words that Git uses in commit mail headers.
fn decode_rfc2047(value: &str) -> String {
    let mut output = String::new();
    let mut rest = value;

    while let Some(start) = rest.find("=?") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("?=") else {
            output.push_str(&rest[start..]);
            return output;
        };
        let token = &after[..end];
        let mut parts = token.splitn(3, '?');
        let charset = parts.next().unwrap_or_default();
        let encoding = parts.next().unwrap_or_default();
        let data = parts.next().unwrap_or_default();

        if charset.eq_ignore_ascii_case("utf-8") && encoding.eq_ignore_ascii_case("q") {
            output.push_str(&String::from_utf8_lossy(&decode_q_bytes(data)));
        } else {
            output.push_str("=?");
            output.push_str(token);
            output.push_str("?=");
        }
        rest = &after[end + 2..];
    }

    output.push_str(rest);
    output
}

fn decode_q_bytes(data: &str) -> Vec<u8> {
    let bytes = data.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'_' => {
                output.push(b' ');
                index += 1;
            }
            b'=' if index + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok();
                if let Some(value) = hex.and_then(|value| u8::from_str_radix(value, 16).ok()) {
                    output.push(value);
                    index += 3;
                } else {
                    output.push(b'=');
                    index += 1;
                }
            }
            byte => {
                output.push(byte);
                index += 1;
            }
        }
    }
    output
}

fn commit_date(value: &str) -> String {
    DateTime::parse_from_rfc2822(value)
        .map(|date| date.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|_| value.to_string())
}

/// Parse a GitHub `.patch` document into commit evidence.
pub fn parse_commit_patch(patch: &str, sha: &str) -> CommitEvidence {
    let subject = header_field(patch, "Subject").unwrap_or_default();
    let subject = decode_rfc2047(subject);
    let subject = PATCH_PREFIX_RE.replace(&subject, "").trim().to_string();

    let author = header_field(patch, "From").unwrap_or_default();
    let author = decode_rfc2047(author);
    let author = EMAIL_RE.replace(&author, "").trim().to_string();

    let date = header_field(patch, "Date")
        .map(commit_date)
        .unwrap_or_default();

    let mut files: Vec<ChangedFile> = Vec::new();
    let mut current: Option<usize> = None;

    for line in patch.lines() {
        if line.starts_with("diff --git ") {
            if let Some(captures) = DIFF_GIT_RE.captures(line) {
                files.push(ChangedFile {
                    path: captures[2].to_string(),
                    added: 0,
                    removed: 0,
                });
                current = Some(files.len() - 1);
            } else {
                current = None;
            }
            continue;
        }

        let Some(index) = current else {
            continue;
        };
        if line.starts_with('+') && !line.starts_with("+++") {
            files[index].added += 1;
        } else if line.starts_with('-') && !line.starts_with("---") {
            files[index].removed += 1;
        }
    }

    CommitEvidence {
        sha: sha.to_string(),
        fetched: true,
        subject,
        author,
        date,
        files,
        patch: patch.to_string(),
    }
}

/// Pull human-readable test names from added lines in a patch.
///
/// Tests added by a security fix often describe the intended trigger in plain
/// language. Treat them as reading hints, not as proof.
pub fn extract_test_names(patch: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in patch.lines() {
        if !line.starts_with('+') || line.starts_with("+++") {
            continue;
        }
        for regex in [&*TEST_NAME_RE, &*PYTHON_TEST_NAME_RE] {
            for captures in regex.captures_iter(line) {
                let Some(name) = captures.get(1).map(|capture| capture.as_str().trim()) else {
                    continue;
                };
                if !name.is_empty() && !names.iter().any(|existing| existing == name) {
                    names.push(name.to_string());
                }
            }
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATCH: &str = r#"From 1234567890abcdef1234567890abcdef12345678 Mon Sep 17 00:00:00 2001
From: =?UTF-8?q?Iv=C3=A1n_Ovejero?= <ivan@example.com>
Date: Tue, 18 Nov 2025 16:55:47 +0100
Subject: [PATCH] Harden expression evaluation

---
 src/sandbox.py | 4 ++--
 tests/test_sandbox.py | 3 +++
 pnpm-lock.yaml | 1 +
 3 files changed, 5 insertions(+), 3 deletions(-)

diff --git a/src/sandbox.py b/src/sandbox.py
index 1111111..2222222 100644
--- a/src/sandbox.py
+++ b/src/sandbox.py
@@ -1,3 +1,3 @@
-old line
+new line
 context
-other old
+other new
diff --git a/tests/test_sandbox.py b/tests/test_sandbox.py
new file mode 100644
index 0000000..3333333
--- /dev/null
+++ b/tests/test_sandbox.py
@@ -0,0 +1,3 @@
+def test_blocks_process_access():
+    result = evaluate("{{ (function(){ return this.process })() }}")
+    assert result == {}
diff --git a/pnpm-lock.yaml b/pnpm-lock.yaml
index 4444444..5555555 100644
--- a/pnpm-lock.yaml
+++ b/pnpm-lock.yaml
@@ -1 +1 @@
-old
+new
"#;

    #[test]
    fn parses_patch_metadata() {
        let commit = parse_commit_patch(PATCH, "1234567890abcdef1234567890abcdef12345678");
        assert!(commit.fetched);
        assert_eq!(commit.short_sha(), "1234567");
        assert_eq!(commit.subject, "Harden expression evaluation");
        assert_eq!(commit.author, "Iván Ovejero");
        assert_eq!(commit.date, "2025-11-18");
        assert_eq!(commit.added(), 6);
        assert_eq!(commit.removed(), 3);
    }

    #[test]
    fn classifies_files() {
        let commit = parse_commit_patch(PATCH, "1234567");
        let categories: Vec<FileCategory> =
            commit.files.iter().map(ChangedFile::category).collect();
        assert!(categories.contains(&FileCategory::Source));
        assert!(categories.contains(&FileCategory::Test));
        assert!(categories.contains(&FileCategory::Lock));
    }

    #[test]
    fn extracts_test_names_without_duplicates() {
        let names = extract_test_names(PATCH);
        assert_eq!(names, vec!["test_blocks_process_access"]);
    }
}
