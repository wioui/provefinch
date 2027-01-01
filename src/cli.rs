//! Command line interface definitions and dispatch.

use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand};
use serde_json::{Value, json};

use crate::casefile;
use crate::config::Config;
use crate::error::{Error, Result};
use crate::init;
use crate::seo;
use crate::upgrade;

#[derive(Debug, Parser)]
#[command(
    name = "provefinch",
    version,
    about = "Generate an evidence-backed CVE case file from a CVE ID, advisory, or fix commit",
    long_about = "Generate an evidence-backed CVE case file from a CVE ID, advisory URL, or a prepared config.\n\nUse `init` to seed a config from a CVE/GHSA identifier and an LLM prompt that fills the research fields. Use `check` to validate a config without the network. Use `new` to fetch evidence, patches, source context, and generate the case tree. Use `upgrade` to install the latest GitHub release."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Seed a cve.toml config from a CVE/GHSA ID or advisory URL for an LLM to complete.
    Init(InitArgs),
    /// Validate a cve.toml config with no network and write nothing.
    Check(CheckArgs),
    /// Create a case file directory from a TOML config.
    New(NewArgs),
    /// Print the GitHub repository quick wins for a config or generated case file.
    Github(GithubArgs),
    /// Check the latest GitHub release and install it over the running binary.
    Upgrade(UpgradeArgs),
}

#[derive(Debug, Args)]
pub struct InitArgs {
    /// CVE ID, GHSA ID, or advisory URL containing one.
    pub input: String,

    /// Output directory (default: ./<id>).
    #[arg(long)]
    pub out: Option<PathBuf>,

    /// Overwrite generated seed files if the output directory already exists.
    #[arg(long)]
    pub force: bool,

    /// Skip the OSV lookup; generate the seed and prompt from the input only.
    #[arg(long)]
    pub offline: bool,

    /// Print one JSON object on stdout; human text and warnings go to stderr.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct CheckArgs {
    /// Path to the TOML config file.
    pub config: PathBuf,

    /// Print one JSON object on stdout; human text and warnings go to stderr.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct NewArgs {
    /// Path to the TOML config file.
    pub config: PathBuf,

    /// Output directory (default: ./<repo-name>).
    #[arg(long)]
    pub out: Option<PathBuf>,

    /// Overwrite generated files if the output directory already exists.
    #[arg(long)]
    pub force: bool,

    /// Skip OSV and commit downloads; generate from the config only.
    #[arg(long)]
    pub offline: bool,

    /// Do not copy patches or source files into evidence/; link them on GitHub instead.
    #[arg(long)]
    pub no_source_snapshot: bool,

    /// Print one JSON object on stdout; human text and warnings go to stderr.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct GithubArgs {
    /// A cve.toml file or a generated case-file directory containing one.
    pub path: PathBuf,

    /// Print one JSON object on stdout; human text and warnings go to stderr.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct UpgradeArgs {
    /// Print one JSON object on stdout; human text and warnings go to stderr.
    #[arg(long)]
    pub json: bool,
}

impl Cli {
    /// Whether the selected subcommand asked for JSON output.
    pub fn json(&self) -> bool {
        match &self.command {
            Commands::Init(args) => args.json,
            Commands::Check(args) => args.json,
            Commands::New(args) => args.json,
            Commands::Github(args) => args.json,
            Commands::Upgrade(args) => args.json,
        }
    }
}

/// Output of a successful command, before it is printed.
#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub exit_code: u8,
    pub json: Value,
    pub human: Vec<String>,
}

/// JSON object printed on stdout when a command fails with `--json`.
pub fn json_error(error: &Error) -> Value {
    json!({
        "provefinch": casefile::VERSION,
        "schema": 1,
        "error": {
            "code": error.code(),
            "message": error.to_string(),
            "next": error.next_step(),
        }
    })
}

/// JSON object printed when the command line itself cannot be parsed.
pub fn json_usage_error(message: &str) -> Value {
    json!({
        "provefinch": casefile::VERSION,
        "schema": 1,
        "error": {
            "code": "usage",
            "message": message,
            "next": "Run `provefinch <command> --help` and correct the command.",
        }
    })
}

/// Run the selected command.
///
/// `exit_code` is `0` on success, `1` when the case file was written but some
/// evidence could not be fetched, and errors are returned as `Err` (exit 2).
pub fn run(cli: Cli) -> Result<CommandOutput> {
    match cli.command {
        Commands::Init(args) => run_init(&args),
        Commands::Check(args) => run_check(&args),
        Commands::New(args) => run_new(&args),
        Commands::Github(args) => run_github(&args),
        Commands::Upgrade(args) => run_upgrade(&args),
    }
}

fn run_init(args: &InitArgs) -> Result<CommandOutput> {
    let outcome = init::init(&args.input, args.out.as_deref(), args.force, args.offline)?;
    let next = "give LLM-CONFIG-PROMPT.md to your agent";
    let closing = format!(
        "Seeded {} · {} fields to fill · next: {next}",
        outcome.target_id, outcome.fields_to_fill
    );
    let human = vec![
        "Next:".to_string(),
        "  1. Open this folder in your agent and give it LLM-CONFIG-PROMPT.md.".to_string(),
        format!(
            "  2. Review cve.toml, then run: provefinch new {}",
            outcome.dir.join("cve.toml").display()
        ),
        "  3. In the case folder, follow LLM-PROMPT.md, then LLM-VERIFY-PROMPT.md.".to_string(),
        String::new(),
        closing,
    ];
    let json = json!({
        "provefinch": casefile::VERSION,
        "schema": 1,
        "kind": "init",
        "dir": outcome.dir.to_string_lossy(),
        "files": outcome.files,
        "fields_to_fill": outcome.fields_to_fill,
        "warnings": outcome.warnings,
        "next": next,
    });
    Ok(CommandOutput {
        exit_code: 0,
        json,
        human,
    })
}

fn run_check(args: &CheckArgs) -> Result<CommandOutput> {
    let config = Config::load_checked(&args.config)?;
    let count = config.fix_commits.len();
    let closing = format!(
        "Checked {} · 0 fields missing · {} fix {} · nothing fetched",
        args.config.display(),
        count,
        if count == 1 { "commit" } else { "commits" }
    );
    let json = json!({
        "provefinch": casefile::VERSION,
        "schema": 1,
        "kind": "check",
        "path": args.config.to_string_lossy(),
        "valid": true,
        "fields_missing": 0,
        "fix_commits": config.fix_commits,
        "warnings": Vec::<String>::new(),
    });
    Ok(CommandOutput {
        exit_code: 0,
        json,
        human: vec![closing],
    })
}

fn load_config_from_path(path: &Path) -> Result<Config> {
    if path.is_dir() {
        Config::load(&path.join("cve.toml"))
    } else {
        Config::load(path)
    }
}

fn run_new(args: &NewArgs) -> Result<CommandOutput> {
    let config = Config::load(&args.config)?;
    let outcome = casefile::generate(
        &config,
        &args.config,
        args.out.as_deref(),
        args.force,
        args.offline,
        args.no_source_snapshot,
    )?;
    let dir = outcome.dir;
    let files = outcome.files;
    let missing_count = outcome.report.missing.len();
    let missing = outcome.report.missing;
    let warnings = outcome.report.warnings;
    let dir_name = dir
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
        .unwrap_or_else(|| dir.display().to_string());
    let (exit_code, next, closing) = if missing_count == 0 {
        let next = "read evidence/README.md and LLM-PROMPT.md";
        (
            0,
            next.to_string(),
            format!(
                "Filed {dir_name} · {} files · status: unverified · next: {next}",
                files.len()
            ),
        )
    } else {
        (
            1,
            "read missing and retry later".to_string(),
            format!("Incomplete: {missing_count} pieces of evidence missing (see above)"),
        )
    };
    let human = vec![
        "Next:".to_string(),
        "  1. Read evidence/README.md, then LLM-PROMPT.md in full.".to_string(),
        "  2. Reproduce the PoC in a lab, then fill LLM-VERIFY-PROMPT.md.".to_string(),
        "  3. Complete CHECKLIST.md, then apply GITHUB.md.".to_string(),
        String::new(),
        closing,
    ];
    let json = json!({
        "provefinch": casefile::VERSION,
        "schema": 1,
        "kind": "new",
        "dir": dir.to_string_lossy(),
        "files": files,
        "missing": missing,
        "warnings": warnings,
        "status": "unverified",
        "next": next,
    });
    Ok(CommandOutput {
        exit_code,
        json,
        human,
    })
}

fn run_github(args: &GithubArgs) -> Result<CommandOutput> {
    let config = load_config_from_path(&args.path)?;
    let repo_name = config.repo_name();
    let description = seo::repo_description(&config);
    let topics = seo::effective_topics(&config);
    let homepage = seo::homepage(&config);
    let commands = seo::gh_commands(&config);

    let mut human = vec![
        format!("Repository: {repo_name}"),
        format!("Description: {description}"),
        format!("Topics: {}", topics.join(", ")),
    ];
    if let Some(homepage) = homepage {
        human.push(format!("Homepage: {homepage}"));
    }
    human.push(String::new());
    human.push("Commands:".to_string());
    human.extend(commands.iter().cloned());
    human.push(String::new());
    human.push(format!(
        "Printed {} commands for {repo_name} · nothing was changed or published",
        commands.len()
    ));

    let json = json!({
        "provefinch": casefile::VERSION,
        "schema": 1,
        "kind": "github",
        "repo_name": repo_name,
        "description": description,
        "topics": topics,
        "homepage": homepage,
        "commands": commands,
    });
    Ok(CommandOutput {
        exit_code: 0,
        json,
        human,
    })
}

fn run_upgrade(_args: &UpgradeArgs) -> Result<CommandOutput> {
    let outcome = upgrade::upgrade()?;
    let path = outcome.path.display().to_string();
    let human = if outcome.updated {
        vec![
            format!("Downloaded and verified provefinch {}", outcome.latest),
            format!(
                "Upgraded provefinch {} to {} in {path}",
                outcome.current, outcome.latest
            ),
        ]
    } else if outcome.current == outcome.latest {
        vec![format!(
            "Already on the latest release: provefinch {} in {path}",
            outcome.current
        )]
    } else {
        vec![format!(
            "Already ahead of the latest release: provefinch {} (latest {}) in {path}",
            outcome.current, outcome.latest
        )]
    };
    let json = json!({
        "provefinch": casefile::VERSION,
        "schema": 1,
        "kind": "upgrade",
        "current": outcome.current,
        "latest": outcome.latest,
        "updated": outcome.updated,
        "path": path,
    });
    Ok(CommandOutput {
        exit_code: 0,
        json,
        human,
    })
}
