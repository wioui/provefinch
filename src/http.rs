//! Minimal blocking HTTP helpers.
//!
//! Only public HTTPS endpoints are used: OSV for advisory metadata and GitHub's
//! `.patch` endpoint for fix commits. Both work without authentication.

use std::time::Duration;

use ureq::Agent;

use crate::error::Result;

pub const USER_AGENT: &str = concat!("cve-casefile/", env!("CARGO_PKG_VERSION"));

fn agent() -> Agent {
    let config = Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .build();
    config.into()
}

/// Fetch a URL as UTF-8 text.
pub fn get_text(url: &str) -> Result<String> {
    let agent = agent();
    let mut response = agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .header("Accept", "*/*")
        .call()?;
    let body = response.body_mut().read_to_string()?;
    Ok(body)
}
