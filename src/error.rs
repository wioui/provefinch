//! Error type used by the library, CLI, and tests.

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] ureq::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("TOML parse error: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("invalid config: {0}")]
    Config(String),

    #[error("template error: {0}")]
    Template(String),

    #[error("date error: {0}")]
    Date(String),

    #[error(
        "output directory already exists and is not empty: {0}\nUse --force to overwrite generated files, or choose another --out."
    )]
    OutputExists(PathBuf),

    #[error("output path exists and is not a directory: {0}")]
    OutputNotDirectory(PathBuf),
}

pub type Result<T> = std::result::Result<T, Error>;
