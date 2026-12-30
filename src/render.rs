//! Markdown rendering helpers.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::config::Config;
use crate::error::{Error, Result};
use crate::osv;
use crate::util::badge_text;

static PLACEHOLDER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{([A-Z][A-Z0-9_]*)\}\}").expect("valid placeholder regex"));
static CWE_NUMBER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)").expect("valid CWE number regex"));

/// Substitute `{{TOKEN}}` placeholders exactly once.
///
/// Unknown tokens are an error so a typo cannot silently ship into a public
/// write-up.
pub fn render_template(template: &str, values: &HashMap<String, String>) -> Result<String> {
    let mut output = String::with_capacity(template.len());
    let mut last = 0;

    for captures in PLACEHOLDER_RE.captures_iter(template) {
        let Some(full) = captures.get(0) else {
            continue;
        };
        output.push_str(&template[last..full.start()]);
        let Some(key) = captures.get(1) else {
            continue;
        };
        let key = key.as_str();
        let Some(value) = values.get(key) else {
            return Err(Error::Template(format!(
                "unknown placeholder {{{{{key}}}}} in template"
            )));
        };
        output.push_str(value);
        last = full.end();
    }

    output.push_str(&template[last..]);
    Ok(output)
}

pub fn cwe_ids(config: &Config, osv: Option<&Value>) -> Vec<String> {
    if !config.cwe.is_empty() {
        config.cwe.clone()
    } else {
        osv::cwe_ids(osv)
    }
}

pub fn render_cwe(cwes: &[String]) -> String {
    if cwes.is_empty() {
        return "TODO: add CWE".to_string();
    }
    cwes.iter()
        .map(|cwe| {
            if let Some(captures) = CWE_NUMBER_RE.captures(cwe) {
                if let Some(number) = captures.get(1) {
                    return format!(
                        "[{cwe}](https://cwe.mitre.org/data/definitions/{}.html)",
                        number.as_str()
                    );
                }
            }
            cwe.clone()
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn render_cvss(osv: Option<&Value>) -> String {
    let severities = osv::severity(osv);
    if severities.is_empty() {
        return "TODO: add CVSS".to_string();
    }
    severities
        .iter()
        .map(|(kind, score)| format!("{kind} `{score}`"))
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn render_badges(config: &Config) -> String {
    let mut badges = vec![format!(
        "[![CVE](https://img.shields.io/badge/CVE-{}-red)]({})",
        badge_text(&config.id),
        config.cve_url()
    )];
    badges.push(format!(
        "[![Product](https://img.shields.io/badge/product-{}-0ea5e9)]({})",
        badge_text(&config.product),
        config.repo_url()
    ));
    if let Some(patched) = &config.patched {
        badges.push(format!(
            "![Patched](https://img.shields.io/badge/patched-{}-brightgreen)",
            badge_text(patched)
        ));
    }
    badges.join(" ")
}

pub fn render_timeline(entries: &[(String, String)]) -> String {
    let mut entries = entries.to_vec();
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    entries
        .iter()
        .map(|(date, text)| format!("- **{date}** — {text}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_placeholders() {
        let mut values = HashMap::new();
        values.insert("NAME".to_string(), "CVE".to_string());
        assert_eq!(
            render_template("Hello {{NAME}}", &values).expect("render"),
            "Hello CVE"
        );
    }

    #[test]
    fn unknown_placeholder_errors() {
        let values = HashMap::new();
        let error = render_template("{{MISSING}}", &values).expect_err("should fail");
        assert!(error.to_string().contains("MISSING"));
    }

    #[test]
    fn renders_cwe_links() {
        assert_eq!(
            render_cwe(&["CWE-913".to_string()]),
            "[CWE-913](https://cwe.mitre.org/data/definitions/913.html)"
        );
    }
}
