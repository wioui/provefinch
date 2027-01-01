//! provefinch: turn a public CVE advisory and its fix commits into a case file.

pub mod casefile;
pub mod cli;
pub mod config;
pub mod error;
pub mod http;
pub mod init;
pub mod osv;
pub mod patch;
pub mod render;
pub mod report;
pub mod seo;
pub mod source;
pub mod upgrade;
pub mod util;

pub use error::{Error, Result};
