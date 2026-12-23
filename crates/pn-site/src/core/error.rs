use std::fmt;
use std::io;

#[derive(Debug)]
pub enum SiteError {
    Io(io::Error),
    CliUsage(String),
    InvalidInput(String),
    SecurityViolation(String),
    BrokenLink(String),
    BudgetExceeded(String),
    GateFailure(String),
    DeployFailure(String),
}

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::CliUsage(msg) => write!(f, "CLI usage error: {msg}"),
            Self::InvalidInput(msg) => write!(f, "Invalid input: {msg}"),
            Self::SecurityViolation(msg) => write!(f, "Security violation: {msg}"),
            Self::BrokenLink(msg) => write!(f, "Broken link: {msg}"),
            Self::BudgetExceeded(msg) => write!(f, "Budget exceeded: {msg}"),
            Self::GateFailure(msg) => write!(f, "Verification gate failed: {msg}"),
            Self::DeployFailure(msg) => write!(f, "Deploy failed: {msg}"),
        }
    }
}

impl std::error::Error for SiteError {}

impl From<io::Error> for SiteError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}
