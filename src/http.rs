//! Minimal blocking HTTP helpers.
//!
//! Only public HTTPS endpoints are used: OSV for advisory metadata and GitHub's
//! `.patch` endpoint for fix commits. Both work without authentication.

use std::time::Duration;

use ureq::Agent;

use crate::error::{Error, Result};

pub const USER_AGENT: &str = concat!("provefinch/", env!("CARGO_PKG_VERSION"));
const MAX_RETRY_AFTER_SECS: u64 = 30;

fn agent() -> Agent {
    let config = Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .http_status_as_error(false)
        .build();
    config.into()
}

fn retry_after_seconds(value: Option<&str>) -> u64 {
    value
        .and_then(|raw| raw.trim().parse::<u64>().ok())
        .unwrap_or(0)
        .min(MAX_RETRY_AFTER_SECS)
}

fn call(agent: &Agent, url: &str) -> Result<ureq::http::Response<ureq::Body>> {
    Ok(agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .header("Accept", "*/*")
        .call()?)
}

fn request(url: &str) -> Result<ureq::http::Response<ureq::Body>> {
    let agent = agent();
    let mut response = call(&agent, url)?;
    if response.status().as_u16() == 429 {
        let delay = retry_after_seconds(
            response
                .headers()
                .get("retry-after")
                .and_then(|value| value.to_str().ok()),
        );
        std::thread::sleep(Duration::from_secs(delay));
        response = call(&agent, url)?;
        if response.status().as_u16() == 429 {
            return Err(Error::RateLimited(url.to_string()));
        }
    }
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(Error::Http(ureq::Error::StatusCode(status)));
    }
    Ok(response)
}

/// Fetch a URL as UTF-8 text.
///
/// On HTTP 429, waits for `Retry-After` (capped at 30 seconds) and retries
/// once. A second 429 returns a rate-limit error naming the URL.
pub fn get_text(url: &str) -> Result<String> {
    let mut response = request(url)?;
    Ok(response.body_mut().read_to_string()?)
}

/// Fetch a URL as raw bytes.
///
/// On HTTP 429, waits for `Retry-After` (capped at 30 seconds) and retries
/// once. A second 429 returns a rate-limit error naming the URL.
pub fn get_bytes(url: &str) -> Result<Vec<u8>> {
    let mut response = request(url)?;
    Ok(response.body_mut().read_to_vec()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn retry_after_is_capped_at_thirty_seconds() {
        assert_eq!(retry_after_seconds(Some("2")), 2);
        assert_eq!(retry_after_seconds(Some("120")), 30);
        assert_eq!(retry_after_seconds(Some("soon")), 0);
        assert_eq!(retry_after_seconds(None), 0);
    }

    #[test]
    fn retries_once_after_a_429_response() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind local test server");
        let address = listener.local_addr().expect("local addr");
        let server = std::thread::spawn(move || {
            for attempt in 0..2 {
                let (mut stream, _) = listener.accept().expect("accept request");
                let mut buffer = [0_u8; 1024];
                let _ = stream.read(&mut buffer);
                let response = if attempt == 0 {
                    "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_string()
                } else {
                    "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
                        .to_string()
                };
                stream
                    .write_all(response.as_bytes())
                    .expect("write response");
            }
        });
        let body = get_text(&format!("http://{address}/file")).expect("retry succeeds");
        assert_eq!(body, "ok");
        server.join().expect("server thread");
    }

    #[test]
    fn second_429_names_the_rate_limit() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind local test server");
        let address = listener.local_addr().expect("local addr");
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().expect("accept request");
                let mut buffer = [0_u8; 1024];
                let _ = stream.read(&mut buffer);
                let response = "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                stream
                    .write_all(response.as_bytes())
                    .expect("write response");
            }
        });
        let error = get_text(&format!("http://{address}/file")).expect_err("second 429 fails");
        assert!(error.to_string().contains("rate limit"));
        server.join().expect("server thread");
    }
}
