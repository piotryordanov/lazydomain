//! Core data types for lazydomain

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a domain name with its name and TLD components
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Domain {
    /// The domain name without TLD (e.g., "example")
    pub name: String,
    /// The top-level domain (e.g., "com")
    pub tld: String,
}

impl Domain {
    /// Creates a new Domain instance
    pub fn new(name: impl Into<String>, tld: impl Into<String>) -> crate::error::Result<Self> {
        let name = name.into();
        let tld = tld.into();

        if name.is_empty() || tld.is_empty() {
            return Err(crate::error::LazyDomainError::InvalidDomain(
                "Name and TLD cannot be empty".to_string(),
            ));
        }

        Ok(Domain { name, tld })
    }

    /// Converts the Domain to a fully qualified domain name
    pub fn to_fqdn(&self) -> String {
        format!("{}.{}", self.name, self.tld)
    }
}

/// Status of a domain availability check
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckStatus {
    /// Domain is available for registration
    Available,
    /// Domain is already registered
    Taken,
    /// Check failed or encountered an error
    Error,
}

/// Result of a domain availability check
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckResult {
    /// The domain name checked
    pub domain: String,
    /// The TLD checked
    pub tld: String,
    /// The availability status
    pub status: CheckStatus,
    /// Optional registrar information (if taken)
    pub registrar: Option<String>,
    /// Optional expiry date (if taken)
    pub expiry_date: Option<DateTime<Utc>>,
    /// Optional error message (if error)
    pub error_message: Option<String>,
    /// Timestamp of the check
    pub checked_at: DateTime<Utc>,
}

impl CheckResult {
    /// Creates a CheckResult for an available domain
    pub fn available(domain: impl Into<String>, tld: impl Into<String>) -> Self {
        CheckResult {
            domain: domain.into(),
            tld: tld.into(),
            status: CheckStatus::Available,
            registrar: None,
            expiry_date: None,
            error_message: None,
            checked_at: Utc::now(),
        }
    }

    /// Creates a CheckResult for a taken domain
    pub fn taken(
        domain: impl Into<String>,
        tld: impl Into<String>,
        registrar: Option<String>,
        expiry_date: Option<DateTime<Utc>>,
    ) -> Self {
        CheckResult {
            domain: domain.into(),
            tld: tld.into(),
            status: CheckStatus::Taken,
            registrar,
            expiry_date,
            error_message: None,
            checked_at: Utc::now(),
        }
    }

    /// Creates a CheckResult for a failed check
    pub fn error(
        domain: impl Into<String>,
        tld: impl Into<String>,
        error_message: impl Into<String>,
    ) -> Self {
        CheckResult {
            domain: domain.into(),
            tld: tld.into(),
            status: CheckStatus::Error,
            registrar: None,
            expiry_date: None,
            error_message: Some(error_message.into()),
            checked_at: Utc::now(),
        }
    }
}

/// TLD preset groups
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum TldPreset {
    /// All available TLDs
    All,
    /// Startup-focused TLDs
    Startup,
    /// Enterprise TLDs
    Enterprise,
    /// Technology TLDs
    Tech,
    /// Most popular TLDs
    Popular,
    /// Custom TLD list
    Custom(Vec<String>),
}

impl TldPreset {
    /// Get the list of TLDs for this preset
    pub fn get_tlds(&self) -> Vec<String> {
        let tlds: Vec<&str> = match self {
            TldPreset::Startup => vec![
                "io", "co", "app", "dev", "tech", "ai",
            ],
            TldPreset::Enterprise => vec![
                "com", "net", "org", "biz", "pro",
            ],
            TldPreset::Tech => vec![
                "dev", "app", "cloud", "digital", "tech", "codes",
            ],
            TldPreset::Popular => vec![
                "com", "net", "org", "io", "co", "ai", "xyz",
            ],
            TldPreset::All => vec![
                "com", "net", "org", "info", "biz", "name", "mobi", "pro",
                "io", "co", "dev", "app", "tech", "cloud", "digital", "ai",
                "xyz", "online", "site", "store", "shop", "club", "live",
                "solutions", "services", "consulting", "management", "ventures",
            ],
            TldPreset::Custom(tlds) => return tlds.clone(),
        };
        
        tlds.into_iter().map(|s| s.to_string()).collect()
    }
}

/// Application state
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum AppState {
    /// Waiting for input
    Idle,
    /// Currently checking domains
    Searching,
    /// Showing results
    Results,
    /// Showing details for selected domain
    Details,
}
