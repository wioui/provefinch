//! OSV advisory lookup and small accessors for its JSON shape.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::config::Config;
use crate::error::{Error, Result};
use crate::http;
use crate::report::Report;

const OSV_BASE: &str = "https://api.osv.dev/v1/vulns";

static GHSA_IN_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)GHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}").expect("valid GHSA regex")
});
static GITHUB_COMMIT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^https?://github\.com/([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)/commit/([0-9a-f]{7,40})/?$",
    )
    .expect("valid GitHub commit URL regex")
});

pub fn ghsa_from_text(value: &str) -> Option<String> {
    GHSA_IN_TEXT_RE
        .find(value)
        .map(|found| found.as_str().to_string())
}

/// Fetch the OSV record for the configured ID or advisory.
///
/// The GitHub-reviewed advisory record is preferred when it is available: it
/// usually contains richer source references than the CVE mirror, which helps
/// the evidence bundle and the LLM handoff. The CVE record is still the
/// fallback.
///
/// Network errors are reported as warnings and treated as "no OSV data", so a
/// case file can still be generated from the config alone.
pub fn fetch_osv(config: &Config, report: &mut Report) -> Result<Option<Value>> {
    let mut candidates = Vec::new();
    if let Some(advisory) = &config.advisory {
        if let Some(ghsa) = ghsa_from_text(advisory) {
            candidates.push(ghsa);
        }
    }
    if !candidates
        .iter()
        .any(|id| id.eq_ignore_ascii_case(&config.id))
    {
        candidates.push(config.id.clone());
    }

    fetch_osv_by_ids(&candidates, report)
}

/// Fetch an OSV record for `init`, where a missing record is an error.
///
/// A 404 for every candidate is `not_found`; a failed request is `network`.
pub fn fetch_osv_required(identifiers: &[String]) -> Result<Value> {
    let mut network_error: Option<String> = None;
    let mut tried: Vec<String> = Vec::new();
    for identifier in identifiers {
        if identifier.is_empty()
            || tried
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(identifier))
        {
            continue;
        }
        tried.push(identifier.clone());

        let url = format!("{OSV_BASE}/{identifier}");
        match http::get_text(&url) {
            Ok(body) => match serde_json::from_str::<Value>(&body) {
                Ok(value) if value.is_object() => return Ok(value),
                Ok(_) => {
                    network_error = Some(format!(
                        "OSV returned a non-object payload for {identifier}"
                    ));
                }
                Err(error) => {
                    network_error = Some(format!(
                        "OSV returned invalid JSON for {identifier}: {error}"
                    ));
                }
            },
            Err(Error::Http(ureq::Error::StatusCode(404))) => {}
            Err(error) => {
                network_error = Some(format!("OSV lookup failed for {identifier}: {error}"));
            }
        }
    }

    if let Some(message) = network_error {
        Err(Error::Network(message))
    } else {
        Err(Error::NotFound(format!(
            "no OSV record found for {}",
            identifiers.join(" or ")
        )))
    }
}

/// Fetch the first available OSV record for a list of identifiers.
///
/// Used by `new`, where a missing record is a warning and a missing piece of
/// evidence rather than a fatal error.
pub fn fetch_osv_by_ids(identifiers: &[String], report: &mut Report) -> Result<Option<Value>> {
    let mut seen = Vec::new();
    for identifier in identifiers {
        if identifier.is_empty()
            || seen
                .iter()
                .any(|existing: &String| existing.eq_ignore_ascii_case(identifier))
        {
            continue;
        }
        seen.push(identifier.clone());

        let url = format!("{OSV_BASE}/{identifier}");
        match http::get_text(&url) {
            Ok(body) => match serde_json::from_str::<Value>(&body) {
                Ok(value) if value.is_object() => return Ok(Some(value)),
                Ok(_) => report.warn(format!(
                    "OSV returned a non-object payload for {identifier}"
                )),
                Err(error) => report.warn(format!(
                    "OSV returned invalid JSON for {identifier}: {error}"
                )),
            },
            Err(error) => report.warn(format!("OSV lookup failed for {identifier}: {error}")),
        }
    }

    Ok(None)
}

/// GitHub commit references in an OSV record, as `(repo, lowercase sha)`.
fn commit_references(osv: &Value) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    let Some(references) = osv.get("references").and_then(Value::as_array) else {
        return found;
    };

    for reference in references {
        let Some(url) = reference.get("url").and_then(Value::as_str) else {
            continue;
        };
        let Some(captures) = GITHUB_COMMIT_RE.captures(url.trim()) else {
            continue;
        };
        let repo = captures[1].to_string();
        let sha = captures[2].to_ascii_lowercase();
        if !found.iter().any(|(existing_repo, existing_sha)| {
            existing_repo.eq_ignore_ascii_case(&repo) && existing_sha == &sha
        }) {
            found.push((repo, sha));
        }
    }

    found
}

/// Repositories named by GitHub commit URLs in an OSV record, in first-seen order.
pub fn github_commit_repos(osv: &Value) -> Vec<String> {
    let mut repos: Vec<String> = Vec::new();
    for (repo, _) in commit_references(osv) {
        if !repos
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(&repo))
        {
            repos.push(repo);
        }
    }
    repos
}

/// Pull commit SHAs out of `github.com/<repo>/commit/<sha>` references only.
///
/// GitHub advisories often label fix commits as `WEB` references rather than
/// `FIX`; scanning every matching `/commit/<sha>` reference catches both styles
/// while ignoring forks and other repositories.
pub fn fix_commits_for_repo(osv: &Value, repo: &str) -> Vec<String> {
    let repo = repo.trim();
    let mut commits = Vec::new();
    for (found_repo, sha) in commit_references(osv) {
        if found_repo.eq_ignore_ascii_case(repo) && !commits.contains(&sha) {
            commits.push(sha);
        }
    }
    commits
}

/// Pull commit SHAs from GitHub commit references, whatever repository they name.
///
/// Used by `init`, where the repository may not be known yet.
pub fn fix_commits_from_osv(osv: &Value) -> Vec<String> {
    let mut commits = Vec::new();
    for (_, sha) in commit_references(osv) {
        if !commits.contains(&sha) {
            commits.push(sha);
        }
    }
    commits
}

/// Return `(url, label)` for the vendor advisory.
pub fn resolve_advisory(config: &Config, osv: Option<&Value>) -> (String, String) {
    if let Some(advisory) = &config.advisory {
        let advisory = advisory.trim();
        if advisory.starts_with("http://") || advisory.starts_with("https://") {
            let label = ghsa_from_text(advisory).unwrap_or_else(|| "Vendor advisory".to_string());
            return (advisory.to_string(), label);
        }
        if let Some(ghsa) = ghsa_from_text(advisory) {
            return (
                format!(
                    "https://github.com/{}/security/advisories/{ghsa}",
                    config.repo
                ),
                ghsa,
            );
        }
        if advisory.to_ascii_uppercase().starts_with("CVE-") {
            return (
                format!("https://www.cve.org/CVERecord?id={advisory}"),
                advisory.to_string(),
            );
        }
        return (advisory.to_string(), "Vendor advisory".to_string());
    }

    if let Some(osv) = osv {
        if let Some(references) = osv.get("references").and_then(Value::as_array) {
            for reference in references {
                let Some(url) = reference.get("url").and_then(Value::as_str) else {
                    continue;
                };
                let looks_like_advisory = url.contains("security/advisories")
                    || (url.contains("advisories") && url.to_ascii_uppercase().contains("GHSA-"));
                if looks_like_advisory {
                    let label =
                        ghsa_from_text(url).unwrap_or_else(|| "Vendor advisory".to_string());
                    return (url.to_string(), label);
                }
            }
        }

        if let Some(aliases) = osv.get("aliases").and_then(Value::as_array) {
            for alias in aliases {
                if let Some(alias) = alias.as_str() {
                    if let Some(ghsa) = ghsa_from_text(alias) {
                        return (
                            format!(
                                "https://github.com/{}/security/advisories/{ghsa}",
                                config.repo
                            ),
                            ghsa,
                        );
                    }
                }
            }
        }
    }

    (config.cve_url(), "Advisory".to_string())
}

pub fn summary(osv: Option<&Value>) -> Option<&str> {
    osv.and_then(|value| value.get("summary"))
        .and_then(Value::as_str)
}

pub fn details(osv: Option<&Value>) -> Option<&str> {
    osv.and_then(|value| value.get("details"))
        .and_then(Value::as_str)
}

pub fn published_date(osv: Option<&Value>) -> Option<String> {
    let value = osv
        .and_then(|value| value.get("published"))
        .and_then(Value::as_str)?;
    let date: String = value.chars().take(10).collect();
    if date.is_empty() { None } else { Some(date) }
}

pub fn cwe_ids(osv: Option<&Value>) -> Vec<String> {
    osv.and_then(|value| value.get("database_specific"))
        .and_then(|value| value.get("cwe_ids"))
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub fn severity(osv: Option<&Value>) -> Vec<(String, String)> {
    osv.and_then(|value| value.get("severity"))
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(|value| {
                    let kind = value.get("type").and_then(Value::as_str)?.to_string();
                    let score = value.get("score").and_then(Value::as_str)?.to_string();
                    Some((kind, score))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn references(osv: Option<&Value>) -> Vec<Value> {
    osv.and_then(|value| value.get("references"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_commit_references_regardless_of_type() {
        let record = json!({
            "references": [
                {"type": "FIX", "url": "https://github.com/acme/app/commit/1111111111111111111111111111111111111111/"},
                {"type": "WEB", "url": "https://github.com/acme/app/commit/2222222222222222222222222222222222222222"},
                {"type": "WEB", "url": "https://github.com/acme/app/pull/12"},
                {"type": "WEB", "url": "https://github.com/acme/app/commit/2222222222222222222222222222222222222222"}
            ]
        });
        assert_eq!(
            fix_commits_for_repo(&record, "acme/app"),
            vec![
                "1111111111111111111111111111111111111111",
                "2222222222222222222222222222222222222222"
            ]
        );
        assert_eq!(
            fix_commits_from_osv(&record),
            vec![
                "1111111111111111111111111111111111111111",
                "2222222222222222222222222222222222222222"
            ]
        );
    }

    #[test]
    fn keeps_commit_references_only_from_the_configured_repo() {
        let record = json!({
            "references": [
                {"type": "WEB", "url": "https://github.com/upstream/app/commit/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
                {"type": "WEB", "url": "https://github.com/fork/app/commit/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},
                {"type": "WEB", "url": "https://example.com/upstream/app/commit/cccccccccccccccccccccccccccccccccccccccc"},
                {"type": "WEB", "url": "https://github.com/upstream/app/commit/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/"}
            ]
        });
        assert_eq!(
            fix_commits_for_repo(&record, "upstream/app"),
            vec!["aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"]
        );
        assert_eq!(
            fix_commits_for_repo(&record, "fork/app"),
            vec!["bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"]
        );
        assert_eq!(
            github_commit_repos(&record),
            vec!["upstream/app", "fork/app"]
        );
    }
}
