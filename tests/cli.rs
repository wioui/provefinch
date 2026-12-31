use std::fs;
use std::path::Path;
use std::process::Command;

use regex::Regex;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_provefinch");

const CONFIG: &str = r#"
id = "CVE-2025-0001"
product = "Example"
repo = "example/product"
fix_commits = ["1234567890abcdef1234567890abcdef12345678"]
title = "Example — CVE-2025-0001: Test issue"
type = "Test issue"
affected = "Example < 2.0"
patched = "2.0"
requirements = ["Authenticated user"]
topics = ["Example Topic"]
repro = """
**Lab environment:** Example container 1.0.

Run: `docker run --rm example:1.0`
"""
"#;

fn write_config(directory: &TempDir) -> std::path::PathBuf {
    let path = directory.path().join("cve.toml");
    fs::write(&path, CONFIG).expect("write config");
    path
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(BIN).args(args).output().expect("run binary")
}

fn assert_no_placeholders(path: &Path) {
    let text = fs::read_to_string(path).expect("read generated file");
    let regex = Regex::new(r"\{\{[A-Z][A-Z0-9_]*\}\}").expect("placeholder regex");
    assert!(
        !regex.is_match(&text),
        "unresolved placeholder in {}",
        path.display()
    );
}

#[test]
fn offline_generation_creates_a_complete_skeleton() {
    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);
    let out_dir = directory.path().join("casefile");

    let output = run(&[
        "new",
        config_path.to_str().expect("config path"),
        "--out",
        out_dir.to_str().expect("out path"),
        "--offline",
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    for file in [
        "README.md",
        "SECURITY.md",
        "LLM-PROMPT.md",
        "LLM-VERIFY-PROMPT.md",
        "CHECKLIST.md",
        "GITHUB.md",
        "cve.json",
        "cve.toml",
        "evidence/README.md",
    ] {
        assert!(out_dir.join(file).exists(), "missing {file}");
    }

    let readme = fs::read_to_string(out_dir.join("README.md")).expect("read readme");
    assert!(readme.contains("# Example — CVE-2025-0001: Test issue"));
    assert!(readme.contains("TODO: add the minimal proof of concept here."));
    assert!(readme.contains("Example container 1.0"));
    assert!(readme.contains("## Demo"));
    assert!(readme.contains("## Reproduction"));
    assert!(readme.contains("## Verification"));
    assert!(readme.contains("**CWE:** TODO: add CWE · **CVSS:** TODO: add CVSS"));
    let first_lines: String = readme.lines().take(15).collect::<Vec<_>>().join("\n");
    assert!(first_lines.contains("Public, patched vulnerability · lab use only."));
    assert!(
        first_lines.contains("This case file should contain no binaries and no package installs.")
    );
    let security = fs::read_to_string(out_dir.join("SECURITY.md")).expect("read security");
    assert!(security.contains("Report a vulnerability"));
    assert!(security.contains("https://github.com/wioui/provefinch"));

    let positions: Vec<usize> = [
        "## Summary",
        "## Affected Versions",
        "## Requirements",
        "## Proof of Concept",
        "## Demo",
        "## Expected Output",
    ]
    .iter()
    .map(|heading| readme.find(heading).expect(heading))
    .collect();
    assert!(positions.windows(2).all(|window| window[0] < window[1]));
    assert!(readme.len() < 8_000, "README draft should stay compact");

    let github = fs::read_to_string(out_dir.join("GITHUB.md")).expect("read github");
    assert!(github.contains("gh repo create example-CVE-2025-0001-exploit-provefinch"));
    assert!(github.contains("--add-topic example-topic"));

    let prompt = fs::read_to_string(out_dir.join("LLM-PROMPT.md")).expect("read prompt");
    assert!(prompt.contains("Write the completed analysis directly into README.md"));
    assert!(prompt.contains("Status: unverified · draft written with an agent"));
    assert!(prompt.contains("assets/demo.svg"));
    assert!(prompt.contains("500–900 words"));

    let verify_prompt =
        fs::read_to_string(out_dir.join("LLM-VERIFY-PROMPT.md")).expect("read verify prompt");
    assert!(verify_prompt.contains("Your results"));
    assert!(verify_prompt.contains("Verification"));
    assert!(verify_prompt.contains("Status: unverified · draft written with an agent"));

    let record: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(out_dir.join("cve.json")).unwrap()).unwrap();
    assert_eq!(record["status"], "unverified");
    assert_eq!(record["id"], "CVE-2025-0001");
    assert_eq!(record["seo"]["topics"][0], "cve");
    assert_eq!(record["llm_prompt"], "LLM-PROMPT.md");
    assert_eq!(record["llm_verify_prompt"], "LLM-VERIFY-PROMPT.md");
    assert_eq!(record["source_files"].as_array().unwrap().len(), 0);
    assert!(
        record["repro"]
            .as_str()
            .unwrap()
            .contains("Example container 1.0")
    );

    for file in [
        "README.md",
        "LLM-PROMPT.md",
        "LLM-VERIFY-PROMPT.md",
        "CHECKLIST.md",
        "GITHUB.md",
        "evidence/README.md",
    ] {
        assert_no_placeholders(&out_dir.join(file));
    }
}

#[test]
fn no_source_snapshot_links_without_copying_files() {
    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);
    let out_dir = directory.path().join("casefile");

    let output = run(&[
        "new",
        config_path.to_str().expect("config path"),
        "--out",
        out_dir.to_str().expect("out path"),
        "--offline",
        "--no-source-snapshot",
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!out_dir.join("evidence/source").exists());
    assert!(!out_dir.join("evidence/commits").exists());
    let prompt = fs::read_to_string(out_dir.join("LLM-PROMPT.md")).expect("read prompt");
    assert!(!prompt.contains("evidence/commits/"));
    assert!(!prompt.contains("evidence/source/"));
}

#[test]
fn refuses_to_overwrite_unless_forced() {
    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);
    let out_dir = directory.path().join("casefile");
    fs::create_dir(&out_dir).unwrap();
    fs::write(out_dir.join("keep.txt"), "do not delete").unwrap();

    let output = run(&[
        "new",
        config_path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("already exists"));
    assert_eq!(
        fs::read_to_string(out_dir.join("keep.txt")).unwrap(),
        "do not delete"
    );

    let output = run(&[
        "new",
        config_path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
        "--force",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("refusing --force"));
    assert_eq!(
        fs::read_to_string(out_dir.join("keep.txt")).unwrap(),
        "do not delete"
    );
    assert!(!out_dir.join("README.md").exists());

    fs::write(
        out_dir.join("cve.json"),
        r#"{"generated_by": "someone else"}"#,
    )
    .unwrap();
    let output = run(&[
        "new",
        config_path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
        "--force",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("refusing --force"));
    assert!(!out_dir.join("README.md").exists());
}

#[test]
fn force_keeps_an_edited_readme_and_writes_the_generated_draft() {
    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);
    let out_dir = directory.path().join("casefile");

    let output = run(&[
        "new",
        config_path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
    ]);
    assert!(output.status.success());

    let readme_path = out_dir.join("README.md");
    let edited = format!(
        "{}\nAGENT EDIT: completed analysis.\n",
        fs::read_to_string(&readme_path).unwrap()
    );
    fs::write(&readme_path, &edited).unwrap();

    let output = run(&[
        "new",
        config_path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
        "--force",
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read_to_string(&readme_path).unwrap(), edited);
    assert!(out_dir.join("README.generated.md").exists());
    assert!(String::from_utf8_lossy(&output.stderr).contains("warning:"));
}

#[test]
fn force_clears_stale_evidence() {
    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);
    let out_dir = directory.path().join("casefile");

    let output = run(&[
        "new",
        config_path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
    ]);
    assert!(output.status.success());

    let stale = out_dir.join("evidence/commits/x.patch");
    fs::create_dir_all(stale.parent().unwrap()).unwrap();
    fs::write(&stale, "stale patch").unwrap();

    let output = run(&[
        "new",
        config_path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
        "--force",
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!stale.exists());
    assert!(out_dir.join("evidence/README.md").exists());
}

#[test]
fn init_force_refuses_unknown_folders_and_keeps_an_edited_seed() {
    let directory = TempDir::new().expect("temp dir");
    let out_dir = directory.path().join("seed");
    fs::create_dir(&out_dir).unwrap();
    fs::write(out_dir.join("keep.txt"), "do not delete").unwrap();

    let output = run(&[
        "init",
        "CVE-2026-114516",
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
        "--force",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("refusing --force"));
    assert!(!out_dir.join("cve.toml").exists());

    let out_dir = directory.path().join("seed2");
    let output = run(&[
        "init",
        "CVE-2026-114516",
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
    ]);
    assert!(output.status.success());
    let seed_path = out_dir.join("cve.toml");
    let edited = format!(
        "{}\n# AGENT EDIT\n",
        fs::read_to_string(&seed_path).unwrap()
    );
    fs::write(&seed_path, &edited).unwrap();

    let output = run(&[
        "init",
        "CVE-2026-114516",
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
        "--force",
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read_to_string(&seed_path).unwrap(), edited);
    assert!(out_dir.join("cve.generated.toml").exists());
    assert!(String::from_utf8_lossy(&output.stderr).contains("warning:"));
}

#[test]
fn github_command_prints_quick_wins() {
    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);
    let output = run(&["github", config_path.to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Repository: example-CVE-2025-0001-exploit-provefinch"));
    assert!(stdout.contains("Description: CVE-2025-0001: Example Test issue"));
    assert!(stdout.contains("gh repo create"));
    assert!(stdout.contains("--add-topic example-topic"));
}

#[test]
fn init_offline_creates_seed_prompt_and_reminds_next_steps() {
    let directory = TempDir::new().expect("temp dir");
    let out_dir = directory.path().join("seed");
    let input = "https://github.com/example/product/security/advisories/GHSA-aaaa-bbbb-cccc";

    let output = run(&[
        "init",
        input,
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let seed_path = out_dir.join("cve.toml");
    let prompt_path = out_dir.join("LLM-CONFIG-PROMPT.md");
    assert!(seed_path.exists());
    assert!(prompt_path.exists());
    assert!(!out_dir.join("seed-osv.json").exists());

    let seed = fs::read_to_string(&seed_path).expect("read seed");
    assert!(seed.contains("id = \"GHSA-aaaa-bbbb-cccc\""));
    assert!(seed.contains("repo = \"example/product\""));
    assert!(seed.contains("product = \"\""));
    assert!(seed.contains("fix_commits = []"));
    assert!(seed.contains("TODO: short product name"));
    let _: toml::Value = toml::from_str(&seed).expect("seed should be valid TOML");

    let prompt = fs::read_to_string(&prompt_path).expect("read prompt");
    assert!(prompt.contains("complete cve.toml"));
    assert!(prompt.contains("example/product"));
    assert_no_placeholders(&prompt_path);

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Seeded"));
    assert!(stdout.contains("LLM-CONFIG-PROMPT.md"));
    assert!(stdout.contains("provefinch new"));
    assert!(stdout.contains("LLM-PROMPT.md"));
    assert!(stdout.contains("LLM-VERIFY-PROMPT.md"));
}

fn parse_json(output: &std::process::Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).expect("stdout should be one JSON object")
}

#[test]
fn init_json_output_has_schema_and_kind() {
    let directory = TempDir::new().expect("temp dir");
    let out_dir = directory.path().join("seed");

    let output = run(&[
        "init",
        "CVE-2026-114516",
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(0));

    let value = parse_json(&output);
    assert_eq!(value["provefinch"], env!("CARGO_PKG_VERSION"));
    assert_eq!(value["schema"], 1);
    assert_eq!(value["kind"], "init");
    assert!(value["dir"].as_str().unwrap().contains("seed"));
    assert!(
        value["files"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("cve.toml"))
    );
    assert!(value["fields_to_fill"].as_u64().unwrap() > 0);
    assert!(value["warnings"].as_array().unwrap().is_empty());
    assert_eq!(value["next"], "give LLM-CONFIG-PROMPT.md to your agent");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Seeded CVE-2026-114516"));
}

#[test]
fn check_json_output_has_schema_and_kind_and_rejects_the_init_seed() {
    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);

    let output = run(&["check", config_path.to_str().unwrap(), "--json"]);
    assert_eq!(output.status.code(), Some(0));
    let value = parse_json(&output);
    assert_eq!(value["provefinch"], env!("CARGO_PKG_VERSION"));
    assert_eq!(value["schema"], 1);
    assert_eq!(value["kind"], "check");
    assert_eq!(value["valid"], true);
    assert_eq!(value["fields_missing"], 0);
    assert_eq!(
        value["fix_commits"][0],
        "1234567890abcdef1234567890abcdef12345678"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("Checked "));

    let seed_dir = directory.path().join("seed");
    let init = run(&[
        "init",
        "CVE-2026-114516",
        "--out",
        seed_dir.to_str().unwrap(),
        "--offline",
    ]);
    assert!(init.status.success());
    let seed_config = seed_dir.join("cve.toml");

    let output = run(&["check", seed_config.to_str().unwrap(), "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let value = parse_json(&output);
    assert_eq!(value["provefinch"], env!("CARGO_PKG_VERSION"));
    assert_eq!(value["schema"], 1);
    assert!(value.get("kind").is_none());
    assert_eq!(value["error"]["code"], "invalid_config");
    assert!(
        value["error"]["message"]
            .as_str()
            .unwrap()
            .contains("product")
    );
    assert!(value["error"]["next"].as_str().unwrap().contains("check"));
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("error: invalid config"));
}

#[test]
fn new_json_output_has_schema_and_kind() {
    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);
    let out_dir = directory.path().join("casefile");

    let output = run(&[
        "new",
        config_path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(0));

    let value = parse_json(&output);
    assert_eq!(value["provefinch"], env!("CARGO_PKG_VERSION"));
    assert_eq!(value["schema"], 1);
    assert_eq!(value["kind"], "new");
    assert!(value["dir"].as_str().unwrap().ends_with("casefile"));
    assert!(
        value["files"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("README.md"))
    );
    assert_eq!(value["missing"], serde_json::json!([]));
    assert_eq!(value["warnings"], serde_json::json!([]));
    assert_eq!(value["status"], "unverified");
    assert_eq!(value["next"], "read evidence/README.md and LLM-PROMPT.md");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Filed casefile"));
    assert!(stderr.contains("status: unverified"));
}

#[test]
fn github_json_output_has_schema_and_kind() {
    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);

    let output = run(&["github", config_path.to_str().unwrap(), "--json"]);
    assert_eq!(output.status.code(), Some(0));

    let value = parse_json(&output);
    assert_eq!(value["provefinch"], env!("CARGO_PKG_VERSION"));
    assert_eq!(value["schema"], 1);
    assert_eq!(value["kind"], "github");
    assert_eq!(
        value["repo_name"],
        "example-CVE-2025-0001-exploit-provefinch"
    );
    assert!(
        value["topics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|topic| topic == "provefinch")
    );
    assert!(!value["commands"].as_array().unwrap().is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Printed "));
}

#[test]
fn json_errors_use_stable_codes() {
    let output = run(&["init", "not-an-id", "--offline", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let value = parse_json(&output);
    assert_eq!(value["schema"], 1);
    assert_eq!(value["error"]["code"], "usage");
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("error: "));

    let output = run(&["new", "/nonexistent/cve.toml", "--offline", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let value = parse_json(&output);
    assert_eq!(value["error"]["code"], "not_found");

    let output = run(&["definitely-not-a-command", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let value = parse_json(&output);
    assert_eq!(value["schema"], 1);
    assert_eq!(value["error"]["code"], "usage");

    let directory = TempDir::new().expect("temp dir");
    let config_path = write_config(&directory);
    let out_dir = directory.path().join("casefile");
    fs::create_dir(&out_dir).unwrap();
    fs::write(out_dir.join("keep.txt"), "do not delete").unwrap();
    let output = run(&[
        "new",
        config_path.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--offline",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let value = parse_json(&output);
    assert_eq!(value["error"]["code"], "output_exists");
}
