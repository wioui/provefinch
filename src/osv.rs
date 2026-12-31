//! OSV advisory lookup and small accessors for its JSON shape.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::config::Config;
use crate::error::Result;
use crate::http;

const OSV_BASE: &str = "https://api.osv.dev/v1/vulns";

static GHSA_IN_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)GHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}").expect("valid GHSA regex")
});
static FIX_COMMIT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)/([0-9a-f]{7,40})(?:[?#].*)?$").expect("valid commit URL regex")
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
pub fn fetch_osv(config: &Config) -> Result<Option<Value>> {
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

    fetch_osv_by_ids(&candidates)
}

/// Fetch the first available OSV record for a list of identifiers.
///
/// This is also used by `cve-casefile init`, where the input may be a CVE ID,
/// a GHSA ID, or an advisory URL rather than a complete config.
pub fn fetch_osv_by_ids(identifiers: &[String]) -> Result<Option<Value>> {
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
                Ok(_) => eprintln!("warning: OSV returned a non-object payload for {identifier}"),
                Err(error) => {
                    eprintln!("warning: OSV returned invalid JSON for {identifier}: {error}")
                }
            },
            Err(error) => eprintln!("warning: OSV lookup failed for {identifier}: {error}"),
        }
    }

    Ok(None)
}

/// Pull commit SHAs out of an OSV record's references.
///
/// GitHub advisories often label fix commits as `WEB` references rather than
/// `FIX`; scanning every `/commit/<sha>` reference catches both styles.
pub fn fix_commits_from_osv(osv: &Value) -> Vec<String> {
    let mut commits = Vec::new();
    let Some(references) = osv.get("references").and_then(Value::as_array) else {
        return commits;
    };

    for reference in references {
        let Some(url) = reference.get("url").and_then(Value::as_str) else {
            continue;
        };
        let url = url.trim_end_matches('/');
        if let Some(captures) = FIX_COMMIT_RE.captures(url) {
            if let Some(sha) = captures.get(1) {
                let sha = sha.as_str().to_ascii_lowercase();
                if !commits.contains(&sha) {
                    commits.push(sha);
                }
            }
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
            fix_commits_from_osv(&record),
            vec![
                "1111111111111111111111111111111111111111",
                "2222222222222222222222222222222222222222"
            ]
        );
    }
}
