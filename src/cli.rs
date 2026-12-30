//! Command line interface definitions and dispatch.

use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand};

use crate::casefile;
use crate::config::Config;
use crate::error::Result;
use crate::seo;

#[derive(Debug, Parser)]
#[command(
    name = "cve-casefile",
    version,
    about = "Generate an evidence-backed CVE case file from a public advisory and fix commit",
    long_about = "Generate an evidence-backed CVE case file from a public advisory and fix commit.\n\nThe tool collects the advisory, patch, changed files, and test hints, then renders a repo skeleton for a human researcher to finish and verify."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Create a case file directory from a TOML config.
    New(NewArgs),
    /// Print the GitHub repository quick wins for a config or generated case file.
    Github(GithubArgs),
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
}

#[derive(Debug, Args)]
pub struct GithubArgs {
    /// A cve.toml file or a generated case-file directory containing one.
    pub path: PathBuf,
}

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::New(args) => run_new(&args),
        Commands::Github(args) => run_github(&args),
    }
}

fn load_config_from_path(path: &Path) -> Result<Config> {
    if path.is_dir() {
        Config::load(&path.join("cve.toml"))
    } else {
        Config::load(path)
    }
}

fn run_new(args: &NewArgs) -> Result<()> {
    let config = Config::load(&args.config)?;
    let out_dir = casefile::generate(
        &config,
        &args.config,
        args.out.as_deref(),
        args.force,
        args.offline,
    )?;

    println!("Created {}", out_dir.display());
    println!();
    println!("Next:");
    println!("  1. Read evidence/README.md and the vendor advisory.");
    println!("  2. Hand LLM-PROMPT.md to your own harness/model to write README.md.");
    println!("  3. Review the draft, reproduce the PoC, then fill and run LLM-VERIFY-PROMPT.md.");
    println!("  4. Apply the repository metadata in GITHUB.md.");
    println!("  5. Complete CHECKLIST.md, remove the draft status, and publish.");
    Ok(())
}

fn run_github(args: &GithubArgs) -> Result<()> {
    let config = load_config_from_path(&args.path)?;

    println!("Repository: {}", config.repo_name());
    println!("Description: {}", seo::repo_description(&config));
    println!("Topics: {}", seo::effective_topics(&config).join(", "));
    if let Some(homepage) = seo::homepage(&config) {
        println!("Homepage: {homepage}");
    }
    println!();
    println!("Commands:");
    for command in seo::gh_commands(&config) {
        println!("{command}");
    }
    Ok(())
}
