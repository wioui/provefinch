//! Command line interface definitions and dispatch.

use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand};

use crate::casefile;
use crate::config::Config;
use crate::error::Result;
use crate::init;
use crate::seo;

#[derive(Debug, Parser)]
#[command(
    name = "provefinch",
    version,
    about = "Generate an evidence-backed CVE case file from a CVE ID, advisory, or fix commit",
    long_about = "Generate an evidence-backed CVE case file from a CVE ID, advisory URL, or a prepared config.\n\nUse `init` to seed a config from a CVE/GHSA identifier and an LLM prompt that fills the research fields. Use `new` to fetch evidence, patches, source context, and generate the case tree."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Seed a cve.toml config from a CVE/GHSA ID or advisory URL for an LLM to complete.
    Init(InitArgs),
    /// Create a case file directory from a TOML config.
    New(NewArgs),
    /// Print the GitHub repository quick wins for a config or generated case file.
    Github(GithubArgs),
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
}

#[derive(Debug, Args)]
pub struct GithubArgs {
    /// A cve.toml file or a generated case-file directory containing one.
    pub path: PathBuf,
}

/// Run the selected command and return the process exit code.
///
/// `Ok(0)` means everything succeeded, `Ok(1)` means the case file was written
/// but some evidence could not be fetched, and `Err(_)` is an error (exit 2).
pub fn run(cli: Cli) -> Result<u8> {
    match cli.command {
        Commands::Init(args) => run_init(&args).map(|()| 0),
        Commands::New(args) => run_new(&args),
        Commands::Github(args) => run_github(&args).map(|()| 0),
    }
}

fn run_init(args: &InitArgs) -> Result<()> {
    let outcome = init::init(&args.input, args.out.as_deref(), args.force, args.offline)?;

    println!("Initialized {}", outcome.dir.display());
    println!();
    println!("Files:");
    println!("  cve.toml              # seed; complete every TODO");
    println!("  LLM-CONFIG-PROMPT.md  # hand this to your harness/model");
    if outcome.has_osv {
        println!("  seed-osv.json         # OSV context (verify it)");
    }
    println!();
    println!("Next:");
    println!("  1. Open this folder in your own harness (Claude Code, OpenCode, Codex, ...).");
    println!("  2. Tell it:");
    println!(
        "       Read LLM-CONFIG-PROMPT.md in full, research the missing fields, and complete cve.toml."
    );
    println!("  3. Review the filled cve.toml, then generate the case:");
    println!(
        "       provefinch new {}",
        outcome.dir.join("cve.toml").display()
    );
    println!(
        "  4. In the generated case folder, follow LLM-PROMPT.md, verify the PoC, then LLM-VERIFY-PROMPT.md."
    );
    println!();
    println!("Note: `provefinch new` rejects the seed until the TODO fields are filled.");
    Ok(())
}

fn load_config_from_path(path: &Path) -> Result<Config> {
    if path.is_dir() {
        Config::load(&path.join("cve.toml"))
    } else {
        Config::load(path)
    }
}

fn run_new(args: &NewArgs) -> Result<u8> {
    let config = Config::load(&args.config)?;
    let outcome = casefile::generate(
        &config,
        &args.config,
        args.out.as_deref(),
        args.force,
        args.offline,
        args.no_source_snapshot,
    )?;

    println!("Created {}", outcome.dir.display());
    println!();
    println!("Next:");
    println!("  1. Read evidence/README.md and the vendor advisory.");
    println!("  2. Hand LLM-PROMPT.md to your own harness/model to write README.md.");
    println!("  3. Review the draft, reproduce the PoC, then fill and run LLM-VERIFY-PROMPT.md.");
    println!("  4. Apply the repository metadata in GITHUB.md.");
    println!("  5. Complete CHECKLIST.md, remove the draft status, and publish.");
    let missing = outcome.report.missing.len();
    if missing > 0 {
        println!();
        println!("Incomplete: {missing} pieces of evidence missing (see above)");
        Ok(1)
    } else {
        Ok(0)
    }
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
