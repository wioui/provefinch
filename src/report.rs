//! Warnings and missing-evidence records collected during one command run.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MissingEvidence {
    pub what: String,
    #[serde(rename = "where")]
    pub where_: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub warnings: Vec<String>,
    pub missing: Vec<MissingEvidence>,
}

impl Report {
    pub fn new() -> Self {
        Self::default()
    }

    /// Print a warning to stderr and keep it for structured output.
    pub fn warn(&mut self, message: impl Into<String>) {
        let message = message.into();
        eprintln!("warning: {message}");
        self.warnings.push(message);
    }

    /// Record evidence that could not be fetched.
    pub fn missing(
        &mut self,
        what: impl Into<String>,
        where_: impl Into<String>,
        reason: impl Into<String>,
    ) {
        self.missing.push(MissingEvidence {
            what: what.into(),
            where_: where_.into(),
            reason: reason.into(),
        });
    }
}
