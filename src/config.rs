//! Configuration file parsing and validation.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Deserializer};

use crate::error::{Error, Result};
use crate::util::{encode_path, slugify};

static CVE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^CVE-\d{4}-\d{4,}$").expect("valid CVE regex"));
static GHSA_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^GHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}$").expect("valid GHSA regex")
});
static SHA_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^[0-9a-f]{7,40}$").expect("valid SHA regex"));
static REPO_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[^/\s]+/[^/\s]+$").expect("valid repo regex"));

pub const REPO_NAME_SUFFIX: &str = "-exploit-provefinch";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub id: String,
    pub product: String,
    pub repo: String,

    #[serde(default, alias = "fix_commit", deserialize_with = "one_or_many")]
    pub fix_commits: Vec<String>,

    #[serde(default)]
    pub advisory: Option<String>,

    #[serde(default)]
    pub title: Option<String>,

    #[serde(default, rename = "type")]
    pub vuln_type: Option<String>,

    #[serde(default)]
    pub affected: Option<String>,

    #[serde(default)]
    pub patched: Option<String>,

    #[serde(default, deserialize_with = "one_or_many")]
    pub requirements: Vec<String>,

    /// Optional Markdown block with lab/environment details (image, commands, limits).
    #[serde(default, alias = "environment")]
    pub repro: Option<String>,

    #[serde(default)]
    pub author: Option<String>,

    #[serde(default)]
    pub blog: Option<String>,

    #[serde(default)]
    pub homepage: Option<String>,

    #[serde(default, deserialize_with = "one_or_many")]
    pub cwe: Vec<String>,

    #[serde(default)]
    pub repo_name: Option<String>,

    // SEO / GitHub metadata.
    #[serde(default)]
    pub description: Option<String>,

    #[serde(default, deserialize_with = "one_or_many")]
    pub topics: Vec<String>,

    #[serde(default, deserialize_with = "one_or_many")]
    pub keywords: Vec<String>,
}

fn one_or_many<'de, D>(deserializer: D) -> std::result::Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrVec {
        One(String),
        Many(Vec<String>),
    }

    let value = StringOrVec::deserialize(deserializer)?;
    Ok(match value {
        StringOrVec::One(item) => vec![item],
        StringOrVec::Many(items) => items,
    })
}

fn clean_optional(value: Option<String>) -> Option<String> {
    value
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
}

fn clean_list(values: Vec<String>) -> Vec<String> {
    values
        .into_iter()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

fn dedupe(values: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .into_iter()
        .filter(|item| seen.insert(item.clone()))
        .collect()
}

fn read_config_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            Error::NotFound(format!("config file not found: {}", path.display()))
        } else {
            Error::Io(error)
        }
    })
}

/// Normalize a full or abbreviated commit SHA, accepting a GitHub commit URL.
pub fn normalize_commit(value: &str) -> Result<String> {
    let trimmed = value.trim().trim_end_matches('/');
    let candidate = trimmed.rsplit('/').next().unwrap_or(trimmed);
    if !SHA_RE.is_match(candidate) {
        return Err(Error::Config(format!(
            "'{value}' is not a commit SHA (expected 7-40 hex characters)"
        )));
    }
    Ok(candidate.to_ascii_lowercase())
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = read_config_text(path)?;
        Self::parse(&text)
    }

    /// Load and validate for `provefinch check`: names every empty required
    /// field at once before running the full validation.
    pub fn load_checked(path: &Path) -> Result<Self> {
        let text = read_config_text(path)?;
        Self::check_text(&text)
    }

    fn check_text(text: &str) -> Result<Self> {
        let raw: toml::Value = toml::from_str(text)?;
        let mut missing = Vec::new();
        for field in ["id", "product", "repo"] {
            let present = match raw.get(field) {
                None => false,
                Some(toml::Value::String(value)) => !value.trim().is_empty(),
                Some(_) => true,
            };
            if !present {
                missing.push(field);
            }
        }
        if !missing.is_empty() {
            return Err(Error::Config(format!(
                "missing required field(s): {}",
                missing.join(", ")
            )));
        }
        Self::parse(text)
    }

    pub fn parse(text: &str) -> Result<Self> {
        let config: Self = toml::from_str(text)?;
        config.normalized()
    }

    pub fn normalized(mut self) -> Result<Self> {
        let raw_id = self.id.trim().to_string();
        if CVE_RE.is_match(&raw_id.to_ascii_uppercase()) {
            self.id = raw_id.to_ascii_uppercase();
        } else if GHSA_RE.is_match(&raw_id) {
            self.id = format!("GHSA-{}", raw_id[5..].to_ascii_lowercase());
        } else {
            return Err(Error::Config(
                "'id' must be a CVE ID (for example CVE-2025-68613) or a GHSA ID".into(),
            ));
        }

        self.product = self.product.trim().to_string();
        if self.product.is_empty() {
            return Err(Error::Config("'product' is required".into()));
        }

        self.repo = self.repo.trim().to_string();
        if !REPO_RE.is_match(&self.repo) {
            return Err(Error::Config(
                "'repo' must be in owner/name form (for example n8n-io/n8n)".into(),
            ));
        }

        let mut commits = Vec::new();
        for commit in clean_list(self.fix_commits) {
            let normalized = normalize_commit(&commit)?;
            if !commits.contains(&normalized) {
                commits.push(normalized);
            }
        }
        self.fix_commits = commits;

        self.advisory = clean_optional(self.advisory);
        self.title = clean_optional(self.title);
        self.vuln_type = clean_optional(self.vuln_type);
        self.affected = clean_optional(self.affected);
        self.patched = clean_optional(self.patched);
        self.author = clean_optional(self.author);
        self.blog = clean_optional(self.blog);
        self.homepage = clean_optional(self.homepage);
        self.description = clean_optional(self.description);
        self.repo_name = clean_optional(self.repo_name);
        self.requirements = dedupe(clean_list(self.requirements));
        self.repro = clean_optional(self.repro);
        self.cwe = dedupe(
            clean_list(self.cwe)
                .into_iter()
                .map(|item| item.to_ascii_uppercase())
                .collect(),
        );
        self.topics = clean_list(self.topics);
        self.keywords = clean_list(self.keywords);

        if let Some(name) = &self.repo_name {
            if name.contains('/') || name.contains('\\') || name == "." || name == ".." {
                return Err(Error::Config(
                    "'repo_name' must be a single directory/repository name".into(),
                ));
            }
        }

        Ok(self)
    }

    pub fn is_cve(&self) -> bool {
        CVE_RE.is_match(&self.id)
    }

    pub fn repo_name(&self) -> String {
        if let Some(name) = &self.repo_name {
            return name.clone();
        }
        let base = slugify(&self.product);
        let base = if base.is_empty() { "product" } else { &base };
        format!("{base}-{}{REPO_NAME_SUFFIX}", self.id)
    }

    pub fn repo_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    pub fn cve_url(&self) -> String {
        if self.is_cve() {
            format!("https://www.cve.org/CVERecord?id={}", self.id)
        } else {
            self.osv_url()
        }
    }

    pub fn nvd_url(&self) -> String {
        if self.is_cve() {
            format!("https://nvd.nist.gov/vuln/detail/{}", self.id)
        } else {
            self.osv_url()
        }
    }

    pub fn osv_url(&self) -> String {
        format!("https://osv.dev/vulnerability/{}", self.id)
    }

    pub fn commit_url(&self, sha: &str) -> String {
        format!("https://github.com/{}/commit/{sha}", self.repo)
    }

    pub fn blob_url(&self, sha: &str, path: &str) -> String {
        format!(
            "https://github.com/{}/blob/{sha}/{}",
            self.repo,
            encode_path(path)
        )
    }

    /// The author-supplied homepage, falling back to the blog URL.
    pub fn homepage_url(&self) -> Option<&str> {
        self.homepage.as_deref().or(self.blog.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"
id = "cve-2025-0001"
product = "Example"
repo = "example/product"
fix_commit = "https://github.com/example/product/commit/ABCDEF1234567890abcdef1234567890abcdef12/"
"#;

    #[test]
    fn parses_and_normalizes() {
        let config = Config::parse(MINIMAL).expect("valid config");
        assert_eq!(config.id, "CVE-2025-0001");
        assert_eq!(
            config.repo_name(),
            "example-CVE-2025-0001-exploit-provefinch"
        );
        assert_eq!(
            config.fix_commits,
            vec!["abcdef1234567890abcdef1234567890abcdef12"]
        );
        assert!(config.is_cve());
    }

    #[test]
    fn rejects_bad_id() {
        let error = Config::parse(
            r#"
id = "not-a-cve"
product = "Example"
repo = "example/product"
"#,
        )
        .expect_err("invalid id should fail");
        assert!(error.to_string().contains("'id' must be a CVE ID"));
    }

    #[test]
    fn accepts_ghsa_and_string_lists() {
        let config = Config::parse(
            r#"
id = "GHSA-V98V-FF95-F3CP"
product = "n8n"
repo = "n8n-io/n8n"
requirements = "Authenticated access"
cwe = "CWE-913"
"#,
        )
        .expect("valid config");
        assert_eq!(config.id, "GHSA-v98v-ff95-f3cp");
        assert_eq!(config.requirements, vec!["Authenticated access"]);
        assert_eq!(config.cwe, vec!["CWE-913"]);
        assert!(!config.is_cve());
    }

    #[test]
    fn example_configs_stay_valid() {
        let config = Config::parse(include_str!("../examples/CVE-2025-68613.toml"))
            .expect("examples/CVE-2025-68613.toml should parse");
        assert_eq!(config.repo_name(), "n8n-CVE-2025-68613-exploit-provefinch");
        assert_eq!(config.fix_commits.len(), 1);

        let config = Config::parse(include_str!("../examples/etherpad-CVE-2026-114516.toml"))
            .expect("examples/etherpad-CVE-2026-114516.toml should parse");
        assert_eq!(
            config.repo_name(),
            "etherpad-CVE-2026-114516-exploit-provefinch"
        );
        assert_eq!(config.fix_commits.len(), 1);
    }

    #[test]
    fn accepts_environment_alias_for_repro() {
        let config = Config::parse(
            r#"
id = "CVE-2025-0001"
product = "Example"
repo = "example/product"
environment = """
Lab environment text.
"""
"#,
        )
        .expect("valid config");
        assert_eq!(config.repro.as_deref(), Some("Lab environment text."));
    }

    #[test]
    fn rejects_unknown_fields() {
        let error = Config::parse(
            r#"
id = "CVE-2025-0001"
product = "Example"
repo = "example/product"
typo = true
"#,
        )
        .expect_err("unknown field should fail");
        assert!(error.to_string().contains("unknown field"));
    }
}
