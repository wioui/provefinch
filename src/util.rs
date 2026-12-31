//! Small, dependency-free helpers shared across the crate.

/// Turn an arbitrary label into a lowercase, hyphen-separated slug.
pub fn slugify(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut separated = false;

    for character in input.chars() {
        if character.is_ascii_alphanumeric() {
            if separated && !output.is_empty() {
                output.push('-');
            }
            output.push(character.to_ascii_lowercase());
            separated = false;
        } else {
            separated = true;
        }
    }

    output
}

/// Normalize a value into a GitHub topic.
///
/// GitHub topics are lowercase and use letters, numbers, and hyphens. Returning
/// `None` for empty values keeps generated metadata free of noise.
pub fn normalize_topic(input: &str) -> Option<String> {
    let mut output = String::with_capacity(input.len());
    let mut last_was_hyphen = false;

    for character in input.chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() {
            output.push(character);
            last_was_hyphen = false;
        } else if !last_was_hyphen && !output.is_empty() {
            output.push('-');
            last_was_hyphen = true;
        }
    }

    let trimmed = output.trim_matches('-').to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.chars().take(50).collect())
    }
}

/// Escape a Markdown table cell.
pub fn escape_cell(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', "\\|")
}

/// Percent-encode a repository path for use in a GitHub blob URL.
pub fn encode_path(path: &str) -> String {
    let mut output = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'/') {
            output.push(byte as char);
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

/// Quote a value for a POSIX shell command.
pub fn shell_quote(value: &str) -> String {
    if !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_.:/@%+=".contains(character))
    {
        return value.to_string();
    }

    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Truncate a string to at most `limit` characters, appending an ellipsis.
pub fn truncate_chars(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_string();
    }
    if limit <= 3 {
        return ".".repeat(limit);
    }
    let mut output: String = value.chars().take(limit - 3).collect();
    output.push_str("...");
    output
}

/// Escape text for a shields.io badge message (the path segment form).
pub fn badge_text(value: &str) -> String {
    // Shields uses `-` as a field separator, so literal hyphens are doubled.
    // Spaces and `|` become percent-encoded; most punctuation is left alone.
    value
        .replace('%', "%25")
        .replace('-', "--")
        .replace('_', "__")
        .replace(' ', "%20")
        .replace('|', "%7C")
        .replace('/', "%2F")
        .replace('?', "%3F")
        .replace('#', "%23")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_basics() {
        assert_eq!(slugify("n8n"), "n8n");
        assert_eq!(slugify("Apache HTTP Server"), "apache-http-server");
        assert_eq!(slugify("  C++ / Win32  "), "c-win32");
    }

    #[test]
    fn topic_normalization() {
        assert_eq!(
            normalize_topic("CVE-2025-68613").as_deref(),
            Some("cve-2025-68613")
        );
        assert_eq!(
            normalize_topic("expression injection").as_deref(),
            Some("expression-injection")
        );
        assert_eq!(normalize_topic("  -- "), None);
    }

    #[test]
    fn shell_quoting() {
        assert_eq!(
            shell_quote("n8n-CVE-2025-68613-exploit-provefinch"),
            "n8n-CVE-2025-68613-exploit-provefinch"
        );
        assert_eq!(shell_quote("hello world"), "'hello world'");
        assert_eq!(shell_quote("it's fine"), "'it'\\''s fine'");
    }

    #[test]
    fn escaping_and_truncation() {
        assert_eq!(escape_cell("a | b\nc"), "a \\| b c");
        assert_eq!(truncate_chars("abcdef", 5), "ab...");
        assert_eq!(truncate_chars("abc", 5), "abc");
    }
}
