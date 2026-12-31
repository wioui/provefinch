//! Seed-config bootstrap from a CVE ID, GHSA ID, or advisory URL.
//!
//! The user supplies only an identifier. The tool pre-fills what it can from
//! OSV and writes a prompt for the user's own harness/model to research and
//! complete the remaining fields in `cve.toml`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use chrono::Utc;
use regex::Regex;
use serde_json::Value;

use crate::error::{Error, Result};
use crate::osv;
use crate::render;
use crate::report::Report;

const LLM_CONFIG_PROMPT_TEMPLATE: &str = include_str!("../templates/LLM-CONFIG-PROMPT.md");

static CVE_IN_TEXT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bCVE-\d{4}-\d{4,}\b").expect("valid CVE search regex"));
static GHSA_IN_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bGHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}\b")
        .expect("valid GHSA search regex")
});
static CVE_ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^CVE-\d{4}-\d{4,}$").expect("valid CVE id regex"));
static GHSA_ID_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^GHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}$").expect("valid GHSA id regex")
});
static GITHUB_ADVISORY_URL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)github\.com/([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+)/security/advisories/")
        .expect("valid GitHub advisory URL regex")
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub input: String,
    pub id: String,
    pub advisory: Option<String>,
    pub repo_hint: Option<String>,
}

#[derive(Debug, Clone)]
pub struct InitOutcome {
    pub dir: PathBuf,
    pub target_id: String,
    pub has_osv: bool,
    pub warnings: Vec<String>,
    pub files: Vec<String>,
    pub fields_to_fill: usize,
}

fn normalize_ghsa(value: &str) -> String {
    format!("GHSA-{}", value[5..].to_ascii_lowercase())
}

/// Parse a CVE ID, GHSA ID, or URL containing one of them.
pub fn parse_target(input: &str) -> Result<Target> {
    let input = input.trim();
    if input.is_empty() {
        return Err(Error::Usage("input cannot be empty".into()));
    }

    let cve = CVE_IN_TEXT_RE
        .find(input)
        .map(|found| found.as_str().to_ascii_uppercase());
    let ghsa = GHSA_IN_TEXT_RE
        .find(input)
        .map(|found| normalize_ghsa(found.as_str()));
    let repo_hint = GITHUB_ADVISORY_URL_RE
        .captures(input)
        .map(|captures| format!("{}/{}", &captures[1], &captures[2]));

    if cve.is_none() && ghsa.is_none() {
        return Err(Error::Usage(
            "input must contain a CVE ID (CVE-YYYY-NNNNN) or a GHSA ID".into(),
        ));
    }

    let id = cve.or_else(|| ghsa.clone()).expect("checked above");
    Ok(Target {
        input: input.to_string(),
        id,
        advisory: ghsa,
        repo_hint,
    })
}

fn first_id<F>(record: &Value, is_wanted: F) -> Option<String>
where
    F: Fn(&str) -> bool,
{
    let mut candidates = Vec::new();
    if let Some(id) = record.get("id").and_then(Value::as_str) {
        candidates.push(id);
    }
    if let Some(aliases) = record.get("aliases").and_then(Value::as_array) {
        for alias in aliases {
            if let Some(alias) = alias.as_str() {
                candidates.push(alias);
            }
        }
    }
    candidates.into_iter().find_map(|candidate| {
        let candidate = candidate.trim();
        if is_wanted(candidate) {
            Some(candidate.to_string())
        } else {
            None
        }
    })
}

fn first_cve(record: &Value) -> Option<String> {
    first_id(record, |value| CVE_ID_RE.is_match(value)).map(|value| value.to_ascii_uppercase())
}

fn first_ghsa(record: &Value) -> Option<String> {
    first_id(record, |value| GHSA_ID_RE.is_match(value)).map(|value| normalize_ghsa(&value))
}

fn apply_osv(target: &mut Target, osv: Option<&Value>) {
    let Some(record) = osv else {
        return;
    };

    if !CVE_ID_RE.is_match(&target.id) {
        if let Some(cve) = first_cve(record) {
            target.id = cve;
        }
    }
    if target.advisory.is_none() {
        target.advisory = first_ghsa(record);
    }
}

fn toml_quote(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace(['\n', '\r'], " ")
    )
}

fn render_seed_toml(
    target: &Target,
    fix_commits: &[String],
    cwe: &[String],
    generated_at: &str,
) -> String {
    let mut lines: Vec<String> = vec![
        format!("# provefinch init seed — {}", target.id),
        format!(
            "# Generated {generated_at} with provefinch {}.",
            env!("CARGO_PKG_VERSION")
        ),
        "#".to_string(),
        "# This file is intentionally incomplete. Give LLM-CONFIG-PROMPT.md to your".to_string(),
        "# own harness/model, fill every TODO, then run:".to_string(),
        "#   provefinch new cve.toml".to_string(),
        "#".to_string(),
        "# Only use public advisories with an available fix. Do not guess values.".to_string(),
        String::new(),
        format!("id = {}", toml_quote(&target.id)),
        "product = \"\"            # TODO: short product name, e.g. \"Vite\"".to_string(),
    ];

    if let Some(repo) = &target.repo_hint {
        lines.push(format!(
            "repo = {}          # from the input URL; verify it is the upstream repo",
            toml_quote(repo)
        ));
    } else {
        lines.push("repo = \"\"               # TODO: GitHub repository as owner/name".to_string());
    }

    if let Some(advisory) = &target.advisory {
        lines.push(format!(
            "advisory = {}      # from input or OSV; verify",
            toml_quote(advisory)
        ));
    } else {
        lines.push(
            "advisory = \"\"           # TODO: GHSA ID, vendor advisory ID, or advisory URL"
                .to_string(),
        );
    }

    lines.push(String::new());
    if fix_commits.is_empty() {
        lines.push("fix_commits = []        # TODO: full 40-character fix commit SHAs".to_string());
    } else {
        lines.push(
            "# Extracted from OSV references. Verify and add any missing backports.".to_string(),
        );
        lines.push("fix_commits = [".to_string());
        for sha in fix_commits {
            lines.push(format!("  {},", toml_quote(sha)));
        }
        lines.push("]".to_string());
    }

    lines.extend([
        String::new(),
        r#"title = ""              # TODO: "<product> — <id>: <short vulnerability name>""#
            .to_string(),
        r#"type = ""               # TODO: vulnerability class, e.g. "Remote Code Execution""#
            .to_string(),
        "description = \"\"        # TODO: one factual sentence, max 350 characters".to_string(),
        "affected = \"\"           # TODO: exact vulnerable versions".to_string(),
        "patched = \"\"            # TODO: fixed versions".to_string(),
        "requirements = [        # TODO: attacker preconditions, one per line".to_string(),
        "]".to_string(),
    ]);

    if cwe.is_empty() {
        lines.push("cwe = []                 # optional; verified CWE ID(s)".to_string());
    } else {
        let values = cwe
            .iter()
            .map(|value| toml_quote(value))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("cwe = [{values}]  # from OSV; verify"));
    }
    lines.extend([
        "topics = []              # optional; defaults derive from product/type".to_string(),
        String::new(),
        "# Optional fields".to_string(),
        "# author = \"Your Name\"".to_string(),
        "# repo_name = \"<product>-<id>-exploit-provefinch\"".to_string(),
        "# repro = \"\"\"".to_string(),
        "# <short verified lab setup, image tags, commands>".to_string(),
        "# \"\"\"".to_string(),
    ]);

    format!("{}\n", lines.join("\n"))
}

fn render_config_prompt(
    target: &Target,
    osv: Option<&Value>,
    generated_at: &str,
) -> Result<String> {
    let osv_id = osv
        .and_then(|record| record.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("not available");
    let osv_summary = osv::summary(osv).unwrap_or("not available");

    let mut values = HashMap::new();
    values.insert("TARGET_ID".to_string(), target.id.clone());
    values.insert("TARGET_INPUT".to_string(), target.input.clone());
    values.insert(
        "ADVISORY".to_string(),
        target
            .advisory
            .clone()
            .unwrap_or_else(|| "not known — find the advisory ID/URL".to_string()),
    );
    values.insert(
        "REPO_HINT".to_string(),
        target
            .repo_hint
            .clone()
            .unwrap_or_else(|| "not known — find the primary GitHub repository".to_string()),
    );
    values.insert(
        "OSV_STATUS".to_string(),
        if osv.is_some() {
            "`seed-osv.json` (raw OSV record; verify it)".to_string()
        } else {
            "not available — find the advisory with your own search".to_string()
        },
    );
    values.insert("OSV_ID".to_string(), osv_id.to_string());
    values.insert("OSV_SUMMARY".to_string(), osv_summary.to_string());
    values.insert("GENERATED_AT".to_string(), generated_at.to_string());
    values.insert("VERSION".to_string(), env!("CARGO_PKG_VERSION").to_string());

    render::render_template(LLM_CONFIG_PROMPT_TEMPLATE, &values)
}

fn is_provefinch_seed(out_dir: &Path) -> bool {
    fs::read_to_string(out_dir.join("cve.toml"))
        .map(|text| text.starts_with("# provefinch init seed — "))
        .unwrap_or(false)
}

/// Create a seed config and an LLM research prompt for a CVE/GHSA/input URL.
pub fn init(input: &str, out: Option<&Path>, force: bool, offline: bool) -> Result<InitOutcome> {
    let mut report = Report::new();
    let mut target = parse_target(input)?;

    let osv = if offline {
        None
    } else {
        let mut candidates = Vec::new();
        if let Some(advisory) = &target.advisory {
            if let Some(ghsa) = osv::ghsa_from_text(advisory) {
                candidates.push(ghsa);
            }
        }
        if !candidates
            .iter()
            .any(|id| id.eq_ignore_ascii_case(&target.id))
        {
            candidates.push(target.id.clone());
        }
        Some(osv::fetch_osv_required(&candidates)?)
    };

    apply_osv(&mut target, osv.as_ref());

    let mut out_dir = match out {
        Some(path) => path.to_path_buf(),
        None => PathBuf::from(&target.id),
    };
    if !out_dir.is_absolute() {
        out_dir = std::env::current_dir()?.join(out_dir);
    }
    if out_dir.exists() {
        if !out_dir.is_dir() {
            return Err(Error::OutputNotDirectory(out_dir));
        }
        if fs::read_dir(&out_dir)?.next().is_some() {
            if !force {
                return Err(Error::OutputExists(out_dir));
            }
            if !is_provefinch_seed(&out_dir) {
                return Err(Error::UnsafeForce(out_dir));
            }
        }
    }
    fs::create_dir_all(&out_dir)?;

    let generated_at = Utc::now().format("%Y-%m-%d").to_string();
    let fix_commits = osv
        .as_ref()
        .map(|record| match &target.repo_hint {
            Some(repo) => osv::fix_commits_for_repo(record, repo),
            None => osv::fix_commits_from_osv(record),
        })
        .unwrap_or_default();
    let cwe = osv
        .as_ref()
        .map(|record| osv::cwe_ids(Some(record)))
        .unwrap_or_default();
    let seed = render_seed_toml(&target, &fix_commits, &cwe, &generated_at);
    let prompt = render_config_prompt(&target, osv.as_ref(), &generated_at)?;

    let fields_to_fill = seed.lines().filter(|line| line.contains("TODO")).count();
    let mut files = Vec::new();
    let seed_path = out_dir.join("cve.toml");
    if seed_path.exists() {
        let existing = fs::read_to_string(&seed_path)?;
        if existing != seed {
            fs::write(out_dir.join("cve.generated.toml"), seed)?;
            files.push("cve.generated.toml".to_string());
            report.warn(
                "kept existing cve.toml because it differs from the new seed; wrote cve.generated.toml",
            );
        } else {
            fs::write(&seed_path, seed)?;
        }
    } else {
        fs::write(&seed_path, seed)?;
    }
    files.insert(0, "cve.toml".to_string());
    fs::write(out_dir.join("LLM-CONFIG-PROMPT.md"), prompt)?;
    files.push("LLM-CONFIG-PROMPT.md".to_string());

    let osv_path = out_dir.join("seed-osv.json");
    if let Some(record) = &osv {
        fs::write(&osv_path, serde_json::to_string_pretty(record)? + "\n")?;
        files.push("seed-osv.json".to_string());
    } else if osv_path.exists() {
        fs::remove_file(&osv_path)?;
    }

    Ok(InitOutcome {
        dir: fs::canonicalize(&out_dir)?,
        target_id: target.id,
        has_osv: osv.is_some(),
        warnings: report.warnings,
        files,
        fields_to_fill,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_cve_ghsa_and_advisory_url() {
        let target = parse_target("CVE-2026-140097").expect("cve");
        assert_eq!(target.id, "CVE-2026-140097");
        assert_eq!(target.advisory, None);
        assert_eq!(target.repo_hint, None);

        let target = parse_target("ghsa-p4f5-76q4-ffq7").expect("ghsa");
        assert_eq!(target.id, "GHSA-p4f5-76q4-ffq7");
        assert_eq!(target.advisory.as_deref(), Some("GHSA-p4f5-76q4-ffq7"));
        assert_eq!(target.repo_hint, None);

        let target =
            parse_target("https://github.com/vitejs/vite/security/advisories/GHSA-p4f5-76q4-ffq7")
                .expect("url");
        assert_eq!(target.id, "GHSA-p4f5-76q4-ffq7");
        assert_eq!(target.repo_hint.as_deref(), Some("vitejs/vite"));
    }

    #[test]
    fn enrich_uses_cve_alias_and_ghsa() {
        let mut target = parse_target("GHSA-p4f5-76q4-ffq7").expect("ghsa");
        let record = json!({
            "id": "GHSA-p4f5-76q4-ffq7",
            "aliases": ["CVE-2026-140097"],
            "references": [
                {"type": "WEB", "url": "https://github.com/vitejs/vite/commit/4b4291018a34d1591a6a18ab5c406d5b6a7a4ea1"}
            ]
        });
        apply_osv(&mut target, Some(&record));
        assert_eq!(target.id, "CVE-2026-140097");
        assert_eq!(target.advisory.as_deref(), Some("GHSA-p4f5-76q4-ffq7"));
        assert_eq!(
            osv::fix_commits_from_osv(&record),
            vec!["4b4291018a34d1591a6a18ab5c406d5b6a7a4ea1"]
        );
    }

    #[test]
    fn seed_is_valid_toml_and_marks_todos() {
        let target =
            parse_target("https://github.com/vitejs/vite/security/advisories/GHSA-p4f5-76q4-ffq7")
                .expect("url");
        let seed = render_seed_toml(
            &target,
            &["4b4291018a34d1591a6a18ab5c406d5b6a7a4ea1".to_string()],
            &["CWE-116".to_string()],
            "2026-12-31",
        );
        let parsed: toml::Value = toml::from_str(&seed).expect("valid seed TOML");
        assert_eq!(
            parsed.get("repo").and_then(toml::Value::as_str),
            Some("vitejs/vite")
        );
        assert!(seed.contains("TODO: short product name"));
        assert!(seed.contains("CWE-116"));
    }
}
