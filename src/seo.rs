//! GitHub discoverability helpers: description, topics, and `gh` commands.
//!
//! These are the small metadata fields that GitHub search actually uses. They
//! are intentionally conservative: a handful of accurate topics beats a wall of
//! loosely related keywords.

use crate::config::Config;
use crate::util::{normalize_topic, shell_quote, slugify, truncate_chars};

pub const MAX_DESCRIPTION_CHARS: usize = 350;
pub const MAX_TOPICS: usize = 20;

fn push_topic(topics: &mut Vec<String>, value: &str) {
    if let Some(topic) = normalize_topic(value) {
        if !topics.iter().any(|item| item == &topic) {
            topics.push(topic);
        }
    }
}

fn vulnerability_topics(vuln_type: &str) -> Vec<&'static str> {
    let kind = vuln_type.to_ascii_lowercase();
    let mut topics = Vec::new();

    let mappings: [(&str, &[&str]); 9] = [
        ("remote code execution", &["rce", "remote-code-execution"]),
        ("expression injection", &["expression-injection"]),
        ("cross-site scripting", &["xss"]),
        ("sql injection", &["sql-injection"]),
        ("server-side request forgery", &["ssrf"]),
        ("privilege escalation", &["privilege-escalation"]),
        ("path traversal", &["path-traversal"]),
        ("prototype pollution", &["prototype-pollution"]),
        ("deserialization", &["deserialization"]),
    ];

    for (needle, values) in mappings {
        if kind.contains(needle) {
            topics.extend_from_slice(values);
        }
    }

    topics
}

/// Default topics derived from the case file metadata.
pub fn default_topics(config: &Config) -> Vec<String> {
    let mut topics = Vec::new();
    push_topic(&mut topics, "cve");
    push_topic(&mut topics, &config.id);
    push_topic(&mut topics, &slugify(&config.product));
    push_topic(&mut topics, "vulnerability");
    push_topic(&mut topics, "poc");
    push_topic(&mut topics, "exploit");
    push_topic(&mut topics, "provefinch");
    push_topic(&mut topics, "security-research");
    push_topic(&mut topics, "security-advisory");
    push_topic(&mut topics, "case-file");

    if let Some(vuln_type) = &config.vuln_type {
        for topic in vulnerability_topics(vuln_type) {
            push_topic(&mut topics, topic);
        }
    }

    topics.truncate(MAX_TOPICS);
    topics
}

/// Default topics plus any user-supplied topics, deduplicated and normalized.
pub fn effective_topics(config: &Config) -> Vec<String> {
    let mut topics = default_topics(config);
    for topic in &config.topics {
        push_topic(&mut topics, topic);
    }
    topics.truncate(MAX_TOPICS);
    topics
}

/// The single-line GitHub repository description.
pub fn repo_description(config: &Config) -> String {
    if let Some(description) = &config.description {
        return truncate_chars(description, MAX_DESCRIPTION_CHARS);
    }

    let vuln_type = config
        .vuln_type
        .as_deref()
        .unwrap_or("vulnerability reproduction");
    let mut description = format!(
        "{}: {} {} — case file with PoC, patch evidence, and mitigations.",
        config.id, config.product, vuln_type
    );

    if let Some(patched) = &config.patched {
        description.push_str(&format!(" Patched in {patched}."));
    }

    truncate_chars(&description, MAX_DESCRIPTION_CHARS)
}

pub fn homepage(config: &Config) -> Option<&str> {
    config.homepage_url()
}

/// Keywords for machine-readable metadata, deduplicated and ordered.
pub fn keywords(config: &Config) -> Vec<String> {
    let mut keywords = Vec::new();
    for keyword in &config.keywords {
        if !keywords.iter().any(|item| item == keyword) {
            keywords.push(keyword.clone());
        }
    }
    for topic in effective_topics(config) {
        if !keywords.iter().any(|item| item == &topic) {
            keywords.push(topic);
        }
    }
    keywords
}

/// Copy-paste `gh` commands that create the repo and apply its SEO metadata.
pub fn gh_commands(config: &Config) -> Vec<String> {
    let repo = config.repo_name();
    let description = repo_description(config);
    let topics = effective_topics(config);
    let homepage = homepage(config);

    let mut create = format!(
        "gh repo create {} --public --source . --push --description {}",
        shell_quote(&repo),
        shell_quote(&description)
    );
    if let Some(homepage) = homepage {
        create.push_str(&format!(" --homepage {}", shell_quote(homepage)));
    }

    let mut edit = format!("gh repo edit --description {}", shell_quote(&description));
    if let Some(homepage) = homepage {
        edit.push_str(&format!(" --homepage {}", shell_quote(homepage)));
    }
    for topic in &topics {
        edit.push_str(&format!(" --add-topic {}", shell_quote(topic)));
    }

    vec![create, edit]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config::parse(
            r#"
id = "CVE-2025-68613"
product = "n8n"
repo = "n8n-io/n8n"
type = "Remote Code Execution via Expression Injection"
patched = "1.120.4, 1.121.1, 1.122.0"
"#,
        )
        .expect("valid config")
    }

    #[test]
    fn builds_description_without_hype() {
        let description = repo_description(&config());
        assert!(description.starts_with("CVE-2025-68613: n8n Remote Code Execution"));
        assert!(description.contains("Patched in 1.120.4, 1.121.1, 1.122.0."));
        assert!(description.chars().count() <= MAX_DESCRIPTION_CHARS);
    }

    #[test]
    fn topics_are_normalized_and_clean() {
        let topics = effective_topics(&config());
        assert!(topics.contains(&"cve-2025-68613".to_string()));
        assert!(topics.contains(&"n8n".to_string()));
        assert!(topics.contains(&"rce".to_string()));
        assert!(topics.contains(&"expression-injection".to_string()));
        assert!(topics.iter().all(|topic| topic == &topic.to_lowercase()));
        assert!(topics.len() <= MAX_TOPICS);
    }

    #[test]
    fn commands_include_key_metadata() {
        let commands = gh_commands(&config());
        assert_eq!(commands.len(), 2);
        assert!(commands[0].contains("gh repo create n8n-CVE-2025-68613-exploit-provefinch"));
        assert!(commands[1].contains("--add-topic"));
    }

    #[test]
    fn long_descriptions_are_capped() {
        let mut config = config();
        config.description = Some("x".repeat(400));
        assert_eq!(
            repo_description(&config).chars().count(),
            MAX_DESCRIPTION_CHARS
        );
    }
}
