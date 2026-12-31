//! Relevant source snapshots at the fix commit.
//!
//! The patch shows exactly what changed. The surrounding source file often
//! provides the precondition that makes the change meaningful, so we fetch
//! changed source/test files from the fix commit and keep them next to the
//! patch for the LLM handoff.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::config::Config;
use crate::error::Result;
use crate::http;
use crate::patch::{ChangedFile, CommitEvidence, FileCategory};
use crate::report::Report;
use crate::util::encode_path;

/// Do not pull enormous generated or vendored files into the evidence folder.
pub const MAX_SOURCE_BYTES: usize = 512 * 1024;

static URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"https?://\S+").expect("valid URL regex"));
static PATH_TOKEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z0-9_./-]+").expect("valid path token regex"));

const SOURCE_EXTENSIONS: &[&str] = &[
    "ts",
    "tsx",
    "js",
    "jsx",
    "mjs",
    "cjs",
    "py",
    "go",
    "rs",
    "java",
    "kt",
    "kts",
    "rb",
    "php",
    "cs",
    "c",
    "h",
    "cc",
    "cpp",
    "hpp",
    "swift",
    "m",
    "mm",
    "scala",
    "groovy",
    "clj",
    "ex",
    "exs",
    "lua",
    "pl",
    "pm",
    "r",
    "sh",
    "bash",
    "zsh",
    "fish",
    "ps1",
    "sql",
    "json",
    "yaml",
    "yml",
    "toml",
    "xml",
    "ini",
    "conf",
    "cfg",
    "env",
    "properties",
    "gradle",
    "tf",
    "proto",
    "graphql",
    "gql",
    "vue",
    "svelte",
    "astro",
    "css",
    "scss",
    "sass",
    "less",
    "html",
    "htm",
    "md",
    "markdown",
    "adoc",
    "rst",
    "txt",
    "lock",
    "sum",
    "mod",
    "csproj",
    "fsproj",
    "sln",
    "gemspec",
    "nix",
    "bzl",
    "bazel",
    "ipynb",
    "phtml",
    "twig",
    "erb",
    "haml",
    "liquid",
];

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub commit_sha: String,
    pub short_sha: String,
    pub path: String,
    pub content: String,
    /// Path relative to the generated repository root, using `/` separators.
    pub local_path: String,
    pub raw_url: String,
}

impl SourceFile {
    /// Path relative to the `evidence/` folder, for links in `evidence/README.md`.
    pub fn evidence_relative_path(&self) -> &str {
        self.local_path
            .strip_prefix("evidence/")
            .unwrap_or(&self.local_path)
    }
}

/// Paths from patches or advisories can carry Markdown delimiters or control
/// characters; never copy them into prompts, indexes or terminal output.
pub fn is_safe_display_path(path: &str) -> bool {
    !path.contains('`') && !path.chars().any(char::is_control)
}

fn display_path_for_warning(path: &str) -> &str {
    if is_safe_display_path(path) {
        path
    } else {
        "<path with unusual characters>"
    }
}

/// A path pulled from a patch must stay inside the generated evidence folder.
pub fn is_safe_relative_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

fn is_documentation(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".md", ".rst", ".txt", ".adoc"]
        .iter()
        .any(|extension| lower.ends_with(extension))
}

/// Changed source/test files are useful context; docs and lockfiles are not.
pub fn is_relevant_source(path: &str, category: FileCategory) -> bool {
    category != FileCategory::Lock && !is_documentation(path)
}

fn relevant_files(commit: &CommitEvidence) -> Vec<&ChangedFile> {
    commit
        .files
        .iter()
        .filter(|file| is_relevant_source(&file.path, file.category()))
        .collect()
}

fn is_source_extension(path: &str) -> bool {
    let Some((_, extension)) = path.rsplit_once('.') else {
        return false;
    };
    SOURCE_EXTENSIONS
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(extension))
}

/// Extract repository-relative file paths mentioned in an advisory.
///
/// Advisories often name the vulnerable file, the sanitizer, the route
/// registration, or the test even when the fix only touches one file. Pulling
/// those paths into the evidence snapshot gives the LLM the surrounding code
/// without asking it to guess.
pub fn extract_advisory_paths(text: &str) -> Vec<String> {
    let without_urls = URL_RE.replace_all(text, " ");
    let mut paths = Vec::new();

    for found in PATH_TOKEN_RE.find_iter(&without_urls) {
        let candidate = found
            .as_str()
            .trim_start_matches("./")
            .trim_end_matches('.');
        let directory_has_dot = candidate
            .split('/')
            .rev()
            .skip(1)
            .any(|part| part.contains('.'));
        if candidate.starts_with('/')
            || candidate.starts_with("www.")
            || !candidate.contains('/')
            || directory_has_dot
            || !is_source_extension(candidate)
            || !is_safe_relative_path(candidate)
            || !is_relevant_source(candidate, FileCategory::Source)
        {
            continue;
        }
        if !paths.iter().any(|path| path == candidate) {
            paths.push(candidate.to_string());
        }
        if paths.len() >= 20 {
            break;
        }
    }

    paths
}

fn fetch_source_file(
    config: &Config,
    commit: &CommitEvidence,
    path: &str,
    seen: &mut HashSet<String>,
    sources: &mut Vec<SourceFile>,
    report: &mut Report,
) {
    if !seen.insert(path.to_string()) {
        return;
    }
    if !is_safe_relative_path(path) {
        let display = display_path_for_warning(path);
        report.warn(format!("skipping unsafe source path '{display}'"));
        report.missing(
            "source file",
            format!("{display} at {}", commit.short_sha()),
            "unsafe path",
        );
        return;
    }

    let raw_url = format!(
        "https://raw.githubusercontent.com/{}/{}/{}",
        config.repo,
        commit.sha,
        encode_path(path)
    );

    match http::get_text(&raw_url) {
        Ok(content) if content.len() <= MAX_SOURCE_BYTES => {
            let local_path = format!("evidence/source/{}/{}", commit.short_sha(), path);
            sources.push(SourceFile {
                commit_sha: commit.sha.clone(),
                short_sha: commit.short_sha().to_string(),
                path: path.to_string(),
                content,
                local_path,
                raw_url,
            });
        }
        Ok(content) => {
            let display = display_path_for_warning(path);
            report.warn(format!(
                "source file {} is too large ({} bytes); skipping",
                display,
                content.len()
            ));
            report.missing(
                "source file",
                format!("{display} at {}", commit.short_sha()),
                format!("too large ({} bytes)", content.len()),
            );
        }
        Err(error) => {
            let display = display_path_for_warning(path);
            report.warn(format!(
                "could not fetch source {} at {}: {error}",
                display,
                commit.short_sha()
            ));
            report.missing(
                "source file",
                format!("{display} at {}", commit.short_sha()),
                error.to_string(),
            );
        }
    }
}

/// Download changed source/test files plus paths named in the advisory.
///
/// Failures are warnings: the case file still works from the advisory and
/// patch alone.
pub fn fetch_source_files(
    config: &Config,
    commits: &[CommitEvidence],
    advisory_text: Option<&str>,
    offline: bool,
    report: &mut Report,
) -> Vec<SourceFile> {
    let mut sources = Vec::new();
    if offline {
        return sources;
    }
    let advisory_paths = advisory_text
        .map(extract_advisory_paths)
        .unwrap_or_default();

    for commit in commits {
        if !commit.fetched {
            continue;
        }
        let mut seen = HashSet::new();

        for file in relevant_files(commit) {
            fetch_source_file(config, commit, &file.path, &mut seen, &mut sources, report);
        }
        for path in &advisory_paths {
            fetch_source_file(config, commit, path, &mut seen, &mut sources, report);
        }
    }

    sources
}

/// Persist source snapshots under `evidence/source/<short-sha>/...`.
pub fn write_source_files(out_dir: &Path, sources: &[SourceFile]) -> Result<()> {
    for source in sources {
        let file_path = out_dir.join(&source.local_path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(file_path, &source.content)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal_paths() {
        assert!(is_safe_relative_path("src/node/utils/Minify.ts"));
        assert!(is_safe_relative_path("tests/test_foo.py"));
        assert!(!is_safe_relative_path("../outside"));
        assert!(!is_safe_relative_path("src/../../outside"));
        assert!(!is_safe_relative_path("/etc/passwd"));
        assert!(!is_safe_relative_path("src\\win32.ts"));
        assert!(!is_safe_relative_path("C:/temp/file"));
        assert!(!is_safe_relative_path(""));
    }

    #[test]
    fn keeps_source_and_tests_but_not_docs_or_locks() {
        assert!(is_relevant_source("src/app.ts", FileCategory::Source));
        assert!(is_relevant_source("tests/app.test.ts", FileCategory::Test));
        assert!(!is_relevant_source("CHANGELOG.md", FileCategory::Source));
        assert!(!is_relevant_source("pnpm-lock.yaml", FileCategory::Lock));
        assert!(!is_relevant_source("docs/page.rst", FileCategory::Source));
    }

    #[test]
    fn extracts_paths_from_advisory_prose() {
        let text = "\
            The handler in `src/node/utils/Minify.ts` calls \
            `src/node/utils/sanitizePathname.ts`. The route is registered in \
            src/node/hooks/express/static.ts and configured by src/ep.json. \
            See https://github.com/ether/etherpad/blob/main/src/ignored.ts and \
            also ./src/static/js/pluginfw/plugins.ts.";
        assert_eq!(
            extract_advisory_paths(text),
            vec![
                "src/node/utils/Minify.ts",
                "src/node/utils/sanitizePathname.ts",
                "src/node/hooks/express/static.ts",
                "src/ep.json",
                "src/static/js/pluginfw/plugins.ts",
            ]
        );
    }

    #[test]
    fn ignores_non_paths_and_unsafe_paths() {
        let text = "See https://example.com/a/b.ts, /static/*, ../outside/x.ts, README.md, 1.2/3, settings.json/credentials.json";
        assert!(extract_advisory_paths(text).is_empty());
    }
}
