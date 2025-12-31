//! Lazydomain library
//!
//! This library provides domain availability checking functionality.
//! It's primarily used by the binary, but exposed for testing.

pub mod history;
pub mod checker;
pub mod config;
pub mod constants;
pub mod error;
pub mod export;
pub mod types;

// Re-export commonly used items
pub use history::{HistoryManager, HistoryEntry};
pub use checker::{RdapClient, WhoisClient};
pub use types::{CheckResult, CheckStatus, Domain, TldPreset};
