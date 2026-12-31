//! Case-file generation: fetch evidence, render the template, write the repo.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde_json::{Value, json};

use crate::config::Config;
use crate::error::{Error, Result};
use crate::http;
use crate::osv;
use crate::patch::{self, CommitEvidence, FileCategory};
use crate::render;
use crate::report::Report;
use crate::seo;
use crate::source::{self, SourceFile};
use crate::util::{encode_path, escape_cell};

const README_TEMPLATE: &str = include_str!("../templates/README.md");
const CHECKLIST_TEMPLATE: &str = include_str!("../templates/CHECKLIST.md");
const GITHUB_TEMPLATE: &str = include_str!("../templates/GITHUB.md");
const LLM_PROMPT_TEMPLATE: &str = include_str!("../templates/LLM-PROMPT.md");
const LLM_VERIFY_PROMPT_TEMPLATE: &str = include_str!("../templates/LLM-VERIFY-PROMPT.md");
const SECURITY_TEMPLATE: &str = "# Security\n\nThis case file reproduces a public vulnerability that already has a fix. Report vulnerabilities in the software it documents to the vendor, not here.\n\nIf you think something in this repository is harmful, open an issue or a private report and we will look at it. For a security problem in provefinch itself, use GitHub's private vulnerability reporting: open the **Security** tab of https://github.com/wioui/provefinch and choose **Report a vulnerability**. We aim to reply within 7 days.\n";

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct GenerationOutcome {
    pub dir: PathBuf,
    pub report: Report,
    pub files: Vec<String>,
}

pub fn generate(
    config: &Config,
    config_path: &Path,
    out: Option<&Path>,
    force: bool,
    offline: bool,
    no_source_snapshot: bool,
) -> Result<GenerationOutcome> {
    let mut report = Report::new();
    let mut out_dir = match out {
        Some(path) => path.to_path_buf(),
        None => PathBuf::from(config.repo_name()),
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
            if !is_provefinch_generated(&out_dir) {
                return Err(Error::UnsafeForce(out_dir));
            }
        }
    }
    fs::create_dir_all(&out_dir)?;
    if force {
        let evidence_dir = out_dir.join("evidence");
        match fs::symlink_metadata(&evidence_dir) {
            Ok(metadata) if metadata.file_type().is_dir() => fs::remove_dir_all(&evidence_dir)?,
            Ok(_) => fs::remove_file(&evidence_dir)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }

    let osv = if offline {
        None
    } else {
        osv::fetch_osv(config, &mut report)?
    };
    if osv.is_none() && !offline {
        let where_ = match &config.advisory {
            Some(advisory) => format!("{} ({advisory})", config.id),
            None => config.id.clone(),
        };
        report.missing(
            "OSV record",
            where_,
            "lookup failed or record not found on osv.dev",
        );
    }

    let commit_shas = if config.fix_commits.is_empty() {
        osv.as_ref()
            .map(|record| osv::fix_commits_for_repo(record, &config.repo))
            .unwrap_or_default()
    } else {
        config.fix_commits.clone()
    };
    if let Some(record) = osv.as_ref() {
        check_osv_references(config, record, &commit_shas, &mut report);
    }
    if commit_shas.is_empty() {
        report.warn("no fix commit was supplied and none could be derived from OSV");
    }
    let commits = collect_commits(config, &commit_shas, offline, &mut report);
    let advisory_text = osv.as_ref().map(|record| {
        format!(
            "{}\n{}",
            osv::summary(Some(record)).unwrap_or_default(),
            osv::details(Some(record)).unwrap_or_default()
        )
    });
    let source_files = if no_source_snapshot {
        collect_source_links(config, &commits, advisory_text.as_deref())
    } else {
        source::fetch_source_files(
            config,
            &commits,
            advisory_text.as_deref(),
            offline,
            &mut report,
        )
    };

    let (advisory_url, advisory_label) = osv::resolve_advisory(config, osv.as_ref());
    let generated_at = Utc::now().format("%Y-%m-%d").to_string();
    let files = write_output(
        &out_dir,
        config,
        config_path,
        osv.as_ref(),
        &commits,
        &source_files,
        &advisory_url,
        &advisory_label,
        &generated_at,
        no_source_snapshot,
        &mut report,
    )?;

    Ok(GenerationOutcome {
        dir: fs::canonicalize(&out_dir)?,
        report,
        files,
    })
}

fn sha_matches(left: &str, right: &str) -> bool {
    let left = left.to_ascii_lowercase();
    let right = right.to_ascii_lowercase();
    left.starts_with(&right) || right.starts_with(&left)
}

/// Warn when OSV names a different repository or extra commits not in the config.
fn check_osv_references(
    config: &Config,
    osv: &Value,
    used_commits: &[String],
    report: &mut Report,
) {
    let repos = osv::github_commit_repos(osv);
    if !repos.is_empty()
        && !repos
            .iter()
            .any(|repo| repo.eq_ignore_ascii_case(&config.repo))
    {
        report.warn(format!(
            "no repository named in the OSV commit URLs matches repo {} (OSV names {})",
            config.repo,
            repos.join(", ")
        ));
    }

    let extra: Vec<String> = osv::fix_commits_for_repo(osv, &config.repo)
        .into_iter()
        .filter(|sha| !used_commits.iter().any(|used| sha_matches(sha, used)))
        .collect();
    if !extra.is_empty() {
        report.warn(format!(
            "OSV lists {} commit(s) for {} that are not in fix_commits: {}",
            extra.len(),
            config.repo,
            extra.join(", ")
        ));
    }
}

fn collect_commits(
    config: &Config,
    shas: &[String],
    offline: bool,
    report: &mut Report,
) -> Vec<CommitEvidence> {
    let mut commits = Vec::new();
    for sha in shas {
        let mut evidence = CommitEvidence::new(sha.clone());
        if !offline {
            let url = format!("https://github.com/{}/commit/{sha}.patch", config.repo);
            match http::get_text(&url) {
                Ok(patch) if patch.contains("diff --git ") => {
                    evidence = patch::parse_commit_patch(&patch, sha);
                }
                Ok(_) => {
                    report.warn(format!(
                        "commit {sha} did not return a patch (is it public?)"
                    ));
                    report.missing(
                        "fix commit",
                        sha.clone(),
                        "response did not contain a patch",
                    );
                }
                Err(error) => {
                    report.warn(format!("could not fetch commit {sha}: {error}"));
                    report.missing("fix commit", sha.clone(), error.to_string());
                }
            }
        }
        commits.push(evidence);
    }
    commits
}

fn is_provefinch_generated(out_dir: &Path) -> bool {
    let Ok(text) = fs::read_to_string(out_dir.join("cve.json")) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    value
        .get("generated_by")
        .and_then(Value::as_str)
        .is_some_and(|generated_by| generated_by.starts_with("provefinch "))
}

fn collect_source_links(
    config: &Config,
    commits: &[CommitEvidence],
    advisory_text: Option<&str>,
) -> Vec<SourceFile> {
    let advisory_paths = advisory_text
        .map(source::extract_advisory_paths)
        .unwrap_or_default();
    let mut links = Vec::new();
    for commit in commits {
        if !commit.fetched {
            continue;
        }
        let mut seen = HashSet::new();
        let changed = commit
            .files
            .iter()
            .filter(|file| source::is_relevant_source(&file.path, file.category()))
            .map(|file| file.path.as_str());
        for path in changed.chain(advisory_paths.iter().map(String::as_str)) {
            if !seen.insert(path.to_string())
                || !source::is_safe_relative_path(path)
                || !source::is_safe_display_path(path)
            {
                continue;
            }
            links.push(SourceFile {
                commit_sha: commit.sha.clone(),
                short_sha: commit.short_sha().to_string(),
                path: path.to_string(),
                content: String::new(),
                local_path: String::new(),
                raw_url: config.blob_url(&commit.sha, path),
            });
        }
    }
    links
}

fn effective_title(config: &Config) -> String {
    if let Some(title) = &config.title {
        return title.clone();
    }
    if let Some(vuln_type) = &config.vuln_type {
        format!("{} — {}: {}", config.product, config.id, vuln_type)
    } else {
        format!("{} — {}", config.product, config.id)
    }
}

fn render_fix_commits(config: &Config, commits: &[CommitEvidence]) -> String {
    if commits.is_empty() {
        return "TODO: add fix commit(s)".to_string();
    }
    commits
        .iter()
        .map(|commit| {
            format!(
                "[{}]({})",
                commit.short_sha(),
                config.commit_url(&commit.sha)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_patch_analysis(config: &Config, commits: &[CommitEvidence]) -> String {
    if commits.is_empty() {
        return "No fix commit was supplied. Add the fix commit ID(s) to the config and re-run to populate the patch evidence.".to_string();
    }

    let mut blocks = Vec::new();
    for commit in commits {
        let url = config.commit_url(&commit.sha);
        let mut lines = vec![format!(
            "### Fix commit [`{}`]({})",
            commit.short_sha(),
            url
        )];

        if !commit.fetched {
            lines.push(String::new());
            lines.push(
                "Patch was not fetched (offline run or download failed). Add the commit's diff to `evidence/commits/` after checking it on GitHub."
                    .to_string(),
            );
            blocks.push(lines.join("\n"));
            continue;
        }

        if !commit.subject.is_empty() {
            lines.push(format!("- Subject: {}", commit.subject));
        }
        if !commit.author.is_empty() {
            lines.push(format!("- Author: {}", commit.author));
        }
        if !commit.date.is_empty() {
            lines.push(format!("- Date: {}", commit.date));
        }
        lines.push(format!(
            "- Size: {} files, +{} / -{}",
            commit.files.len(),
            commit.added(),
            commit.removed()
        ));

        for category in [FileCategory::Source, FileCategory::Test, FileCategory::Lock] {
            let files = commit.files_in(category);
            if files.is_empty() {
                continue;
            }
            let rendered = files
                .iter()
                .map(|file| {
                    format!(
                        "[`{}`]({}) (+{}/-{})",
                        file.path,
                        config.blob_url(&commit.sha, &file.path),
                        file.added,
                        file.removed
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("- {}: {rendered}", category.label()));
        }

        lines.push(format!(
            "- Full patch: [`evidence/commits/{}.patch`](evidence/commits/{}.patch)",
            commit.short_sha(),
            commit.short_sha()
        ));
        blocks.push(lines.join("\n"));
    }

    blocks.join("\n\n")
}

fn render_references(
    config: &Config,
    osv: Option<&Value>,
    commits: &[CommitEvidence],
    advisory_url: &str,
) -> String {
    let mut entries: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut add = |label: &str, url: &str| {
        if url.is_empty() || !seen.insert(url.to_string()) {
            return;
        }
        entries.push(format!("- [{label}]({url})"));
    };

    add("CVE record", &config.cve_url());
    add("NVD entry", &config.nvd_url());
    add("OSV record", &config.osv_url());
    add("Vendor advisory", advisory_url);
    for commit in commits {
        add(
            &format!("Fix commit {}", commit.short_sha()),
            &config.commit_url(&commit.sha),
        );
    }
    add("Repository", &config.repo_url());
    if let Some(homepage) = config.homepage_url() {
        add("Author's write-up", homepage);
    }

    if let Some(osv) = osv {
        for reference in osv::references(Some(osv)) {
            let Some(url) = reference.get("url").and_then(Value::as_str) else {
                continue;
            };
            let label = reference
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("Reference");
            add(label, url);
        }
    }

    if entries.is_empty() {
        "- TODO: add references".to_string()
    } else {
        entries.join("\n")
    }
}

fn empty_as_dash(value: Option<String>) -> String {
    value.unwrap_or_else(|| "—".to_string())
}

fn build_readme_values(
    config: &Config,
    osv: Option<&Value>,
    commits: &[CommitEvidence],
    advisory_url: &str,
    advisory_label: &str,
    generated_at: &str,
) -> HashMap<String, String> {
    let summary = osv::summary(osv).unwrap_or("").trim();
    let details = osv::details(osv).unwrap_or("").trim();
    let published = osv::published_date(osv);
    let fix_date = commits
        .iter()
        .map(|commit| commit.date.as_str())
        .filter(|date| !date.is_empty())
        .min()
        .map(str::to_string);

    let timeline = {
        let mut entries: Vec<(String, String)> = Vec::new();
        if let Some(published) = published.clone() {
            entries.push((published, "Advisory published.".to_string()));
        }
        if let Some(fix_date) = fix_date.clone() {
            entries.push((fix_date, "Fix commit authored.".to_string()));
        }
        entries.push((generated_at.to_string(), "Case file generated.".to_string()));
        render::render_timeline(&entries)
    };

    let cwes = render::cwe_ids(config, osv);
    let cwe = escape_cell(&render::render_cwe(&cwes));
    let cvss = escape_cell(&render::render_cvss(osv));

    let requirements = if config.requirements.is_empty() {
        "- TODO: what access does an attacker need?".to_string()
    } else {
        config
            .requirements
            .iter()
            .map(|requirement| format!("- {}", escape_cell(requirement)))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let repro = config
        .repro
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("TODO: add the vulnerable version, image/tag, and lab setup.");

    let vuln_type = escape_cell(
        config
            .vuln_type
            .as_deref()
            .unwrap_or("TODO: classify the vulnerability"),
    );
    let affected = escape_cell(config.affected.as_deref().unwrap_or("TODO: see advisory"));
    let patched = escape_cell(config.patched.as_deref().unwrap_or("TODO: see advisory"));

    let mut values = HashMap::new();
    values.insert("TITLE".to_string(), effective_title(config));
    values.insert("BADGES".to_string(), render::render_badges(config));
    values.insert("CVE_ID".to_string(), config.id.clone());
    values.insert("CVE_URL".to_string(), config.cve_url());
    values.insert("ADVISORY_LABEL".to_string(), advisory_label.to_string());
    values.insert("ADVISORY_URL".to_string(), advisory_url.to_string());
    values.insert(
        "FIX_COMMITS".to_string(),
        render_fix_commits(config, commits),
    );
    values.insert("PRODUCT".to_string(), config.product.clone());
    values.insert("REPO_URL".to_string(), config.repo_url());
    values.insert("SUMMARY".to_string(), {
        if summary.is_empty() {
            "TODO: one-line summary of the vulnerability.".to_string()
        } else {
            summary.to_string()
        }
    });
    values.insert("DETAILS".to_string(), {
        if details.is_empty() {
            "TODO: paste the advisory description.".to_string()
        } else {
            details.to_string()
        }
    });
    values.insert("VULN_TYPE".to_string(), vuln_type);
    values.insert("CWE".to_string(), cwe);
    values.insert("CVSS".to_string(), cvss);
    values.insert("AFFECTED".to_string(), affected);
    values.insert("PATCHED".to_string(), patched);
    values.insert("REQUIREMENTS".to_string(), requirements);
    values.insert("REPRO".to_string(), repro.to_string());
    values.insert(
        "PATCH_ANALYSIS".to_string(),
        render_patch_analysis(config, commits),
    );
    values.insert(
        "REFERENCES".to_string(),
        render_references(config, osv, commits, advisory_url),
    );
    values.insert("TIMELINE".to_string(), timeline);
    values.insert("PUBLISHED".to_string(), empty_as_dash(published));
    values.insert(
        "FIX_DATE".to_string(),
        fix_date.unwrap_or_else(|| "—".to_string()),
    );
    values.insert("GENERATED_AT".to_string(), generated_at.to_string());
    values.insert("VERSION".to_string(), VERSION.to_string());
    values
}

fn build_github_values(
    config: &Config,
    osv: Option<&Value>,
    commits: &[CommitEvidence],
    advisory_url: &str,
    advisory_label: &str,
    generated_at: &str,
) -> HashMap<String, String> {
    let mut values = build_readme_values(
        config,
        osv,
        commits,
        advisory_url,
        advisory_label,
        generated_at,
    );

    let topics = seo::effective_topics(config);
    let topic_list = topics
        .iter()
        .map(|topic| format!("`{topic}`"))
        .collect::<Vec<_>>()
        .join(" ");
    let homepage = match seo::homepage(config) {
        Some(homepage) => format!("[{homepage}]({homepage})"),
        None => "Not set — add your blog or write-up URL.".to_string(),
    };
    let commands = seo::gh_commands(config).join("\n");

    values.insert("REPO_NAME".to_string(), config.repo_name());
    values.insert("DESCRIPTION".to_string(), seo::repo_description(config));
    values.insert("TOPIC_LIST".to_string(), topic_list);
    values.insert("HOMEPAGE".to_string(), homepage);
    values.insert("GH_COMMANDS".to_string(), commands);
    values.insert(
        "SOCIAL_ALT".to_string(),
        format!("{} {} case file screenshot", config.id, config.product),
    );
    values
}

fn source_evidence_link(source: &SourceFile) -> String {
    format!("source/{}/{}", source.short_sha, encode_path(&source.path))
}

fn render_source_files_list(
    source_files: &[SourceFile],
    links_only: bool,
    report: &mut Report,
) -> String {
    if source_files.is_empty() {
        return if links_only {
            "- No source files were linked (offline run or download failure). Rely on the patch and advisory."
                .to_string()
        } else {
            "- No source files were fetched (offline run or download failure). Rely on the patch and advisory."
                .to_string()
        };
    }
    source_files
        .iter()
        .filter(|source| {
            if (links_only || source::is_safe_display_path(&source.local_path))
                && source::is_safe_display_path(&source.path)
            {
                true
            } else {
                report.warn(
                    "dropping a source path that contains a backtick or control character from LLM-PROMPT.md",
                );
                false
            }
        })
        .map(|source| {
            if links_only {
                format!(
                    "- [`{}`]({}) (fix commit `{}`)",
                    source.path, source.raw_url, source.short_sha
                )
            } else {
                format!(
                    "- `{}` (fix commit `{}`)",
                    source.local_path, source.short_sha
                )
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[allow(clippy::too_many_arguments)]
fn build_llm_prompt_values(
    config: &Config,
    osv: Option<&Value>,
    commits: &[CommitEvidence],
    source_files: &[SourceFile],
    advisory_url: &str,
    advisory_label: &str,
    generated_at: &str,
    no_source_snapshot: bool,
    report: &mut Report,
) -> HashMap<String, String> {
    let mut values = build_readme_values(
        config,
        osv,
        commits,
        advisory_url,
        advisory_label,
        generated_at,
    );
    values.insert(
        "SOURCE_FILES".to_string(),
        render_source_files_list(source_files, no_source_snapshot, report),
    );
    values.insert(
        "SOURCE_READ_LIST".to_string(),
        if no_source_snapshot {
            "4. The fix patch and the source files at the fix commit are linked from\n   `evidence/README.md` and the list below (this case file does not copy them)."
                .to_string()
        } else {
            "4. `evidence/commits/` — the raw fix patch(es). This is the specification for\n   the missing check.\n5. `evidence/source/` — relevant source at the fix commit, including\n   advisory-referenced files. Read the surrounding code before describing a\n   code path."
                .to_string()
        },
    );
    values.insert(
        "SOURCE_MISSING_RULE".to_string(),
        if no_source_snapshot {
            "If a file you need is not linked below, say so; do not guess.".to_string()
        } else {
            "If a file you need is not in `evidence/source/`, say so; do not guess.".to_string()
        },
    );
    values.insert(
        "SOURCE_CITE_RULE".to_string(),
        if no_source_snapshot {
            "Cite the GitHub links to the patch and source files where useful.".to_string()
        } else {
            "Cite `evidence/source/` and the patch where useful.".to_string()
        },
    );
    values
}

#[allow(clippy::too_many_arguments)]
fn build_evidence_readme(
    config: &Config,
    osv: Option<&Value>,
    commits: &[CommitEvidence],
    source_files: &[SourceFile],
    advisory_url: &str,
    advisory_label: &str,
    generated_at: &str,
    no_source_snapshot: bool,
    report: &mut Report,
) -> String {
    let mut lines: Vec<String> = vec![
        format!("# Evidence — {}", config.id),
        String::new(),
        format!("Generated with provefinch {VERSION} on {generated_at}."),
        String::new(),
        "This folder is the raw evidence behind the case file. Read it before writing the analysis.".to_string(),
        String::new(),
        "## Advisory".to_string(),
        String::new(),
    ];

    if osv.is_some() {
        lines.push(format!(
            "- [OSV record]({}) — raw copy: [`advisory.json`](advisory.json)",
            config.osv_url()
        ));
    } else {
        lines.push("- OSV record: not available (offline run or lookup failed).".to_string());
    }
    lines.push(format!("- [{advisory_label}]({advisory_url})"));
    lines.push(format!("- [CVE record]({})", config.cve_url()));
    lines.push(format!("- [NVD entry]({})", config.nvd_url()));
    lines.push(String::new());
    lines.push("## Fix commit(s)".to_string());
    lines.push(String::new());

    if commits.is_empty() {
        lines.push("No fix commits were supplied or discovered from OSV.".to_string());
    }

    for commit in commits {
        lines.push(format!("### `{}`", commit.sha));
        lines.push(String::new());
        lines.push(format!("- Commit: <{}>", config.commit_url(&commit.sha)));
        if !commit.fetched {
            lines.push("- Patch: not fetched.".to_string());
            lines.push(String::new());
            continue;
        }
        if !commit.subject.is_empty() {
            lines.push(format!("- Subject: {}", commit.subject));
        }
        if !commit.author.is_empty() {
            lines.push(format!("- Author: {}", commit.author));
        }
        if !commit.date.is_empty() {
            lines.push(format!("- Date: {}", commit.date));
        }
        lines.push(format!(
            "- Stats: {} files, +{} / -{}",
            commit.files.len(),
            commit.added(),
            commit.removed()
        ));
        if no_source_snapshot {
            lines.push(format!(
                "- Raw patch: [`{}.patch`]({}.patch)",
                commit.short_sha(),
                config.commit_url(&commit.sha)
            ));
        } else {
            lines.push(format!(
                "- Raw patch: [`commits/{}.patch`](commits/{}.patch)",
                commit.short_sha(),
                commit.short_sha()
            ));
        }
        lines.push(String::new());

        for category in [FileCategory::Source, FileCategory::Test, FileCategory::Lock] {
            let files = commit.files_in(category);
            if files.is_empty() {
                continue;
            }
            lines.push(format!("**{}**", category.label()));
            lines.push(String::new());
            for file in files {
                if !source::is_safe_display_path(&file.path) {
                    report.warn(
                        "dropping a changed-file path that contains a backtick or control character from evidence/README.md",
                    );
                    continue;
                }
                lines.push(format!(
                    "- [`{}`]({}) (+{}/-{})",
                    file.path,
                    config.blob_url(&commit.sha, &file.path),
                    file.added,
                    file.removed
                ));
            }
            lines.push(String::new());
        }

        let test_names = patch::extract_test_names(&commit.patch);
        if !test_names.is_empty() {
            lines.push("**Test names added by the patch (hint, not proof)**".to_string());
            lines.push(String::new());
            for name in test_names.iter().take(40) {
                lines.push(format!("- `{name}`"));
            }
            if test_names.len() > 40 {
                lines.push(format!("- … and {} more", test_names.len() - 40));
            }
            lines.push(String::new());
        }
    }

    if !source_files.is_empty() {
        lines.push("## Source at the fix commit".to_string());
        lines.push(String::new());
        if no_source_snapshot {
            lines.push(
                "Files at the fix commit on GitHub (this case file does not copy them)."
                    .to_string(),
            );
        } else {
            lines.push("Source and test files at the fix commit: changed files plus paths referenced by the advisory. The raw patch shows the before/after lines.".to_string());
        }
        lines.push(String::new());
        for source in source_files {
            if !source::is_safe_display_path(&source.path)
                || (!no_source_snapshot && !source::is_safe_display_path(&source.local_path))
            {
                report.warn(
                    "dropping a source path that contains a backtick or control character from evidence/README.md",
                );
                continue;
            }
            let link = if no_source_snapshot {
                source.raw_url.clone()
            } else {
                source_evidence_link(source)
            };
            lines.push(format!(
                "- [`{}`]({}) — fix commit `{}`",
                source.path, link, source.short_sha
            ));
        }
        lines.push(String::new());
    }

    if osv.is_some() {
        lines.push("## Advisory references".to_string());
        lines.push(String::new());
        for reference in osv::references(osv) {
            let Some(url) = reference.get("url").and_then(Value::as_str) else {
                continue;
            };
            let kind = reference
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("REFERENCE")
                .to_ascii_uppercase();
            lines.push(format!("- {kind}: <{url}>"));
        }
        lines.push(String::new());
    }

    lines.extend([
        "## Reading notes".to_string(),
        String::new(),
        "- Start with the advisory: it defines affected versions, requirements, and the vendor's description.".to_string(),
        "- Read the source changes next: the fix is the spec for the missing invariant.".to_string(),
        "- Read added tests carefully: they often encode the intended trigger in plain language.".to_string(),
        "- Then reproduce it yourself in a lab and record both the vulnerable and patched results.".to_string(),
        String::new(),
    ]);

    lines.join("\n")
}

#[allow(clippy::too_many_arguments)]
fn build_record(
    config: &Config,
    osv: Option<&Value>,
    commits: &[CommitEvidence],
    source_files: &[SourceFile],
    advisory_url: &str,
    advisory_label: &str,
    generated_at: &str,
    no_source_snapshot: bool,
) -> Value {
    let commits_json: Vec<Value> = commits
        .iter()
        .map(|commit| {
            let files: Vec<Value> = commit
                .files
                .iter()
                .map(|file| {
                    let category = match file.category() {
                        FileCategory::Source => "source",
                        FileCategory::Test => "test",
                        FileCategory::Lock => "lock",
                    };
                    json!({
                        "path": file.path,
                        "added": file.added,
                        "removed": file.removed,
                        "category": category,
                    })
                })
                .collect();
            json!({
                "sha": commit.sha,
                "short_sha": commit.short_sha(),
                "url": config.commit_url(&commit.sha),
                "subject": if commit.subject.is_empty() { None } else { Some(commit.subject.as_str()) },
                "date": if commit.date.is_empty() { None } else { Some(commit.date.as_str()) },
                "fetched": commit.fetched,
                "files": files,
                "patch": if commit.fetched {
                    Some(if no_source_snapshot {
                        format!(
                            "https://github.com/{}/commit/{}.patch",
                            config.repo, commit.sha
                        )
                    } else {
                        format!("evidence/commits/{}.patch", commit.short_sha())
                    })
                } else {
                    None
                },
            })
        })
        .collect();

    json!({
        "schema_version": 1,
        "generated_by": format!("provefinch {VERSION}"),
        "generated_at": generated_at,
        "status": "unverified",
        "id": config.id,
        "product": config.product,
        "repo": config.repo,
        "title": effective_title(config),
        "advisory": {
            "label": advisory_label,
            "url": advisory_url,
        },
        "cve_url": config.cve_url(),
        "nvd_url": config.nvd_url(),
        "osv_url": config.osv_url(),
        "affected": config.affected,
        "patched": config.patched,
        "seo": {
            "description": seo::repo_description(config),
            "topics": seo::effective_topics(config),
            "homepage": seo::homepage(config),
            "keywords": seo::keywords(config),
        },
        "fix_commits": commits_json,
        "source_files": source_files.iter().map(|source| {
            if no_source_snapshot {
                json!({
                    "commit": source.commit_sha,
                    "short_commit": source.short_sha,
                    "path": source.path,
                    "url": source.raw_url,
                })
            } else {
                json!({
                    "commit": source.commit_sha,
                    "short_commit": source.short_sha,
                    "path": source.path,
                    "local_path": source.local_path,
                    "url": source.raw_url,
                })
            }
        }).collect::<Vec<_>>(),
        "llm_prompt": "LLM-PROMPT.md",
        "llm_verify_prompt": "LLM-VERIFY-PROMPT.md",
        "repro": config.repro,
        "has_osv_record": osv.is_some(),
    })
}

#[allow(clippy::too_many_arguments)]
fn write_output(
    out_dir: &Path,
    config: &Config,
    config_path: &Path,
    osv: Option<&Value>,
    commits: &[CommitEvidence],
    source_files: &[SourceFile],
    advisory_url: &str,
    advisory_label: &str,
    generated_at: &str,
    no_source_snapshot: bool,
    report: &mut Report,
) -> Result<Vec<String>> {
    let mut files = Vec::new();
    let mut values = build_readme_values(
        config,
        osv,
        commits,
        advisory_url,
        advisory_label,
        generated_at,
    );
    values.insert(
        "VERIFY_SOURCE_NOTE".to_string(),
        if no_source_snapshot {
            "GitHub links in `evidence/README.md` for the fix patch and changed files (no local snapshot in this case file).".to_string()
        } else {
            "`evidence/source/` and `evidence/commits/` — the fixed source and patch.".to_string()
        },
    );
    let readme = render::render_template(README_TEMPLATE, &values)?;
    let checklist = render::render_template(CHECKLIST_TEMPLATE, &values)?;
    let github_values = build_github_values(
        config,
        osv,
        commits,
        advisory_url,
        advisory_label,
        generated_at,
    );
    let github = render::render_template(GITHUB_TEMPLATE, &github_values)?;
    let llm_values = build_llm_prompt_values(
        config,
        osv,
        commits,
        source_files,
        advisory_url,
        advisory_label,
        generated_at,
        no_source_snapshot,
        report,
    );
    let llm_prompt = render::render_template(LLM_PROMPT_TEMPLATE, &llm_values)?;
    let llm_verify_prompt = render::render_template(LLM_VERIFY_PROMPT_TEMPLATE, &values)?;
    let evidence_readme = build_evidence_readme(
        config,
        osv,
        commits,
        source_files,
        advisory_url,
        advisory_label,
        generated_at,
        no_source_snapshot,
        report,
    );

    let readme_path = out_dir.join("README.md");
    if readme_path.exists() {
        let existing = fs::read_to_string(&readme_path)?;
        if existing != readme {
            fs::write(out_dir.join("README.generated.md"), readme)?;
            files.push("README.generated.md".to_string());
            report.warn(
                "kept existing README.md because it differs from the generated draft; wrote README.generated.md",
            );
        } else {
            fs::write(&readme_path, readme)?;
        }
    } else {
        fs::write(&readme_path, readme)?;
    }
    files.push("README.md".to_string());
    fs::write(out_dir.join("SECURITY.md"), SECURITY_TEMPLATE)?;
    files.push("SECURITY.md".to_string());
    fs::write(out_dir.join("CHECKLIST.md"), checklist)?;
    files.push("CHECKLIST.md".to_string());
    fs::write(out_dir.join("GITHUB.md"), github)?;
    files.push("GITHUB.md".to_string());
    fs::write(out_dir.join("LLM-PROMPT.md"), llm_prompt)?;
    files.push("LLM-PROMPT.md".to_string());
    fs::write(out_dir.join("LLM-VERIFY-PROMPT.md"), llm_verify_prompt)?;
    files.push("LLM-VERIFY-PROMPT.md".to_string());
    fs::write(out_dir.join("cve.toml"), fs::read_to_string(config_path)?)?;
    files.push("cve.toml".to_string());
    fs::write(
        out_dir.join("cve.json"),
        serde_json::to_string_pretty(&build_record(
            config,
            osv,
            commits,
            source_files,
            advisory_url,
            advisory_label,
            generated_at,
            no_source_snapshot,
        ))? + "\n",
    )?;
    files.push("cve.json".to_string());

    let evidence_dir = out_dir.join("evidence");
    fs::create_dir_all(&evidence_dir)?;
    if !no_source_snapshot {
        let commits_dir = evidence_dir.join("commits");
        fs::create_dir_all(&commits_dir)?;
        source::write_source_files(out_dir, source_files)?;
        for source in source_files {
            files.push(source.local_path.clone());
        }
    }
    if let Some(osv) = osv {
        fs::write(
            evidence_dir.join("advisory.json"),
            serde_json::to_string_pretty(osv)? + "\n",
        )?;
        files.push("evidence/advisory.json".to_string());
    }
    if !no_source_snapshot {
        let commits_dir = evidence_dir.join("commits");
        for commit in commits {
            if commit.fetched {
                fs::write(
                    commits_dir.join(format!("{}.patch", commit.short_sha())),
                    &commit.patch,
                )?;
                files.push(format!("evidence/commits/{}.patch", commit.short_sha()));
            }
        }
    }
    fs::write(evidence_dir.join("README.md"), evidence_readme)?;
    files.push("evidence/README.md".to_string());
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source_file(path: &str) -> SourceFile {
        SourceFile {
            commit_sha: "a".repeat(40),
            short_sha: "aaaaaaa".to_string(),
            path: path.to_string(),
            content: String::new(),
            local_path: format!("evidence/source/aaaaaaa/{path}"),
            raw_url: String::new(),
        }
    }

    #[test]
    fn drops_paths_with_backticks_or_control_characters_from_rendered_lists() {
        let sources = vec![source_file("src/ok.rs"), source_file("src/bad`name\n.rs")];
        let mut report = Report::new();
        let rendered = render_source_files_list(&sources, false, &mut report);
        assert!(rendered.contains("src/ok.rs"));
        assert!(!rendered.contains("bad"));
        assert!(!rendered.contains("`name"));
    }

    #[test]
    fn warns_when_osv_names_another_repo_or_extra_commits() {
        let config = Config::parse(
            r#"
id = "CVE-2025-68613"
product = "n8n"
repo = "n8n-io/n8n"
fix_commits = ["08f332015153decdda3c37ad4fcb9f7ba13a7c79"]
"#,
        )
        .expect("config");
        let osv = json!({
            "references": [
                {"type": "WEB", "url": "https://github.com/n8n-io/n8n/commit/08f332015153decdda3c37ad4fcb9f7ba13a7c79"},
                {"type": "WEB", "url": "https://github.com/n8n-io/n8n/commit/1c933358acef527ff61466e53268b41a04be1000"},
                {"type": "WEB", "url": "https://github.com/n8n-io/n8n/commit/39a2d1d60edde89674ca96dcbb3eb076ffff6316"}
            ]
        });
        let mut report = Report::new();
        check_osv_references(&config, &osv, &config.fix_commits, &mut report);
        assert_eq!(report.warnings.len(), 1);
        assert!(report.warnings[0].contains("not in fix_commits"));
        assert!(report.warnings[0].contains("1c933358acef"));
        assert!(report.warnings[0].contains("39a2d1d60edd"));

        let wrong_repo = Config::parse(
            r#"
id = "CVE-2025-68613"
product = "n8n"
repo = "n8n-io/n8n-does-not-exist"
"#,
        )
        .expect("config");
        let mut report = Report::new();
        check_osv_references(&wrong_repo, &osv, &[], &mut report);
        assert_eq!(report.warnings.len(), 1);
        assert!(
            report.warnings[0].contains("no repository named in the OSV commit URLs matches repo")
        );
        assert!(report.warnings[0].contains("n8n-io/n8n"));
    }
}
