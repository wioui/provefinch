//! Upgrade the running binary from the latest public GitHub release.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::http;

const REPO: &str = "wioui/provefinch";
const RELEASES_API: &str = "https://api.github.com/repos/wioui/provefinch/releases/latest";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct UpgradeOutcome {
    pub current: String,
    pub latest: String,
    pub updated: bool,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Version {
    fn parse(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 3
            || parts
                .iter()
                .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
        {
            return None;
        }
        Some(Self {
            major: parts[0].parse().ok()?,
            minor: parts[1].parse().ok()?,
            patch: parts[2].parse().ok()?,
        })
    }

    fn from_tag(tag: &str) -> Option<Self> {
        Self::parse(tag.strip_prefix('v')?)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Debug, Clone)]
struct Release {
    tag: String,
    version: Version,
}

fn upgrade_target_for(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("linux", "x86_64") => Some("x86_64-unknown-linux-musl"),
        ("linux", "aarch64") => Some("aarch64-unknown-linux-musl"),
        ("macos", "x86_64") => Some("x86_64-apple-darwin"),
        ("macos", "aarch64") => Some("aarch64-apple-darwin"),
        _ => None,
    }
}

fn release_target() -> Result<&'static str> {
    upgrade_target_for(env::consts::OS, env::consts::ARCH).ok_or_else(|| {
        Error::Upgrade(format!(
            "no prebuilt release for {}/{}; upgrade supports Linux and macOS (on Windows use WSL)",
            env::consts::OS,
            env::consts::ARCH
        ))
    })
}

fn parse_release(body: &str, target: &str) -> Result<Release> {
    let value: Value = serde_json::from_str(body).map_err(|error| {
        Error::Upgrade(format!(
            "GitHub release response is not valid JSON: {error}"
        ))
    })?;
    let tag = value
        .get("tag_name")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::Upgrade("GitHub release response has no tag_name".into()))?;
    let version = Version::from_tag(tag)
        .ok_or_else(|| Error::Upgrade(format!("latest GitHub release tag is not vX.Y.Z: {tag}")))?;
    let assets = value
        .get("assets")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::Upgrade("GitHub release response has no assets".into()))?;
    let names: Vec<&str> = assets
        .iter()
        .filter_map(|asset| asset.get("name").and_then(Value::as_str))
        .collect();
    let archive = format!("provefinch-{target}.tar.gz");
    if !names.contains(&"SHA256SUMS") || !names.contains(&archive.as_str()) {
        return Err(Error::Upgrade(format!(
            "latest release {tag} has no {archive} or SHA256SUMS asset"
        )));
    }
    Ok(Release {
        tag: tag.to_string(),
        version,
    })
}

fn expected_sha256<'a>(sums: &'a str, file: &str) -> Option<&'a str> {
    for line in sums.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(name) = parts.next() else {
            continue;
        };
        if name.trim_start_matches('*') == file
            && hash.len() == 64
            && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Some(hash);
        }
    }
    None
}

fn sha256_hex(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    let mut output = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut output, "{byte:02x}");
    }
    output
}

struct WorkDir {
    path: PathBuf,
}

impl WorkDir {
    fn new() -> Result<Self> {
        let base = env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let pid = std::process::id();
        for attempt in 0..100_u32 {
            let path = base.join(format!("provefinch-upgrade-{pid}-{nanos}-{attempt}"));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path }),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        }
        Err(Error::Upgrade(
            "could not create a temporary folder for the download".into(),
        ))
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn current_executable() -> Result<PathBuf> {
    let executable = env::current_exe()
        .map_err(|error| Error::Upgrade(format!("cannot find the running executable: {error}")))?;
    Ok(fs::canonicalize(&executable).unwrap_or(executable))
}

fn install_binary(bytes: &[u8], executable: &Path) -> Result<()> {
    let parent = executable.parent().ok_or_else(|| {
        Error::Upgrade(format!(
            "cannot find the folder of {}",
            executable.display()
        ))
    })?;
    let name = executable
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("provefinch");
    let temporary = parent.join(format!(".{name}.upgrade-{}", std::process::id()));
    fs::write(&temporary, bytes).map_err(|error| {
        Error::Upgrade(format!(
            "cannot write next to {}: {error}",
            executable.display()
        ))
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Err(error) = fs::set_permissions(&temporary, fs::Permissions::from_mode(0o755)) {
            let _ = fs::remove_file(&temporary);
            return Err(Error::Upgrade(format!(
                "cannot make {} executable: {error}",
                temporary.display()
            )));
        }
    }
    if let Err(error) = fs::rename(&temporary, executable) {
        let _ = fs::remove_file(&temporary);
        return Err(Error::Upgrade(format!(
            "cannot replace {}: {error}",
            executable.display()
        )));
    }
    Ok(())
}

fn install_archive(
    archive: &[u8],
    sums: &str,
    archive_name: &str,
    top_folder: &str,
    executable: &Path,
) -> Result<()> {
    let expected = expected_sha256(sums, archive_name)
        .ok_or_else(|| Error::Upgrade(format!("SHA256SUMS has no entry for {archive_name}")))?;
    let found = sha256_hex(archive);
    if !found.eq_ignore_ascii_case(expected) {
        return Err(Error::Upgrade(format!(
            "SHA-256 mismatch for {archive_name}: expected {expected}, got {found}"
        )));
    }

    let work = WorkDir::new()?;
    let archive_path = work.path.join(archive_name);
    fs::write(&archive_path, archive)?;
    let binary_member = format!("{top_folder}/provefinch");
    let output = Command::new("tar")
        .arg("-xzOf")
        .arg(&archive_path)
        .arg(&binary_member)
        .output()
        .map_err(|error| {
            Error::Upgrade(format!("cannot run tar to unpack the release: {error}"))
        })?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(Error::Upgrade(format!(
            "could not unpack {archive_name}: {}",
            reason.trim()
        )));
    }
    if output.stdout.is_empty() {
        return Err(Error::Upgrade(format!(
            "release archive {archive_name} has no {binary_member}"
        )));
    }
    install_binary(&output.stdout, executable)
}

/// Install the latest GitHub release over the running executable.
pub fn upgrade() -> Result<UpgradeOutcome> {
    let target = release_target()?;
    let body = http::get_text(RELEASES_API)?;
    let release = parse_release(&body, target)?;
    let current = Version::parse(CURRENT_VERSION).ok_or_else(|| {
        Error::Upgrade(format!("current version is not X.Y.Z: {CURRENT_VERSION}"))
    })?;
    let executable = current_executable()?;
    if release.version <= current {
        return Ok(UpgradeOutcome {
            current: current.to_string(),
            latest: release.version.to_string(),
            updated: false,
            path: executable,
        });
    }

    let archive_name = format!("provefinch-{target}.tar.gz");
    let base = format!(
        "https://github.com/{REPO}/releases/download/{}",
        release.tag
    );
    let sums = http::get_text(&format!("{base}/SHA256SUMS"))?;
    let archive = http::get_bytes(&format!("{base}/{archive_name}"))?;
    let top_folder = format!("provefinch-{}-{target}", release.version);
    install_archive(&archive, &sums, &archive_name, &top_folder, &executable)?;
    Ok(UpgradeOutcome {
        current: current.to_string(),
        latest: release.version.to_string(),
        updated: true,
        path: executable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir as Fixture;

    #[test]
    fn parses_and_orders_versions() {
        let older = Version::from_tag("v0.1.1").expect("valid tag");
        let newer = Version::parse("0.1.2").expect("valid version");
        assert_eq!(older.to_string(), "0.1.1");
        assert!(older < newer);
        assert!(Version::from_tag("0.1.2").is_none());
        assert!(Version::parse("0.1").is_none());
        assert!(Version::parse("v0.1.2").is_none());
        assert!(Version::parse("0.1.x").is_none());
    }

    #[test]
    fn maps_release_targets() {
        assert_eq!(
            upgrade_target_for("linux", "x86_64"),
            Some("x86_64-unknown-linux-musl")
        );
        assert_eq!(
            upgrade_target_for("linux", "aarch64"),
            Some("aarch64-unknown-linux-musl")
        );
        assert_eq!(
            upgrade_target_for("macos", "x86_64"),
            Some("x86_64-apple-darwin")
        );
        assert_eq!(
            upgrade_target_for("macos", "aarch64"),
            Some("aarch64-apple-darwin")
        );
        assert_eq!(upgrade_target_for("windows", "x86_64"), None);
    }

    #[test]
    fn parses_release_json_and_checks_assets() {
        let target = "aarch64-apple-darwin";
        let body = r#"{
            "tag_name": "v0.1.2",
            "assets": [
                {"name": "SHA256SUMS"},
                {"name": "provefinch-aarch64-apple-darwin.tar.gz"}
            ]
        }"#;
        let release = parse_release(body, target).expect("release");
        assert_eq!(release.tag, "v0.1.2");
        assert_eq!(release.version.to_string(), "0.1.2");

        let missing = r#"{
            "tag_name": "v0.1.2",
            "assets": [{"name": "SHA256SUMS"}]
        }"#;
        assert!(parse_release(missing, target).is_err());

        let bad_tag = r#"{
            "tag_name": "latest",
            "assets": [
                {"name": "SHA256SUMS"},
                {"name": "provefinch-aarch64-apple-darwin.tar.gz"}
            ]
        }"#;
        assert!(parse_release(bad_tag, target).is_err());
    }

    #[test]
    fn finds_the_checksum_for_an_asset() {
        let archive = "provefinch-aarch64-apple-darwin.tar.gz";
        let hash = "a".repeat(64);
        let sums = format!("{hash}  SHA256SUMS\n{hash}  {archive}\n");
        assert_eq!(expected_sha256(&sums, archive), Some(hash.as_str()));
        assert_eq!(expected_sha256(&sums, "other.tar.gz"), None);
        assert_eq!(
            expected_sha256(&format!("not-a-hash  {archive}\n"), archive),
            None
        );
    }

    #[test]
    fn rejects_a_bad_checksum_without_replacing_the_binary() {
        let fixture = Fixture::new().expect("temp dir");
        let executable = fixture.path().join("provefinch");
        fs::write(&executable, b"old").expect("write old binary");
        let sums = format!("{}  release.tar.gz\n", "0".repeat(64));
        let error = install_archive(
            b"not an archive",
            &sums,
            "release.tar.gz",
            "provefinch-9.9.9-test",
            &executable,
        )
        .expect_err("checksum mismatch");
        assert!(error.to_string().contains("SHA-256 mismatch"));
        assert_eq!(fs::read(&executable).expect("read old"), b"old");
    }

    #[cfg(unix)]
    #[test]
    fn verifies_unpacks_and_replaces_the_binary() {
        let fixture = Fixture::new().expect("temp dir");
        let top = "provefinch-9.9.9-test-target";
        let source = fixture.path().join(top);
        fs::create_dir(&source).expect("create fixture folder");
        fs::write(source.join("provefinch"), b"new binary\n").expect("write new binary");
        let archive_path = fixture.path().join("release.tar.gz");
        let status = Command::new("tar")
            .arg("-czf")
            .arg(&archive_path)
            .arg("-C")
            .arg(fixture.path())
            .arg(top)
            .status()
            .expect("run tar");
        assert!(status.success());
        let archive = fs::read(&archive_path).expect("read archive");
        let archive_name = "provefinch-test.tar.gz";
        let sums = format!("{}  {archive_name}\n", sha256_hex(&archive));
        let executable = fixture.path().join("current-provefinch");
        fs::write(&executable, b"old").expect("write old binary");

        install_archive(&archive, &sums, archive_name, top, &executable).expect("install archive");
        assert_eq!(
            fs::read(&executable).expect("read installed"),
            b"new binary\n"
        );
    }
}
