//! Search history functionality

use crate::constants::APP_NAME;
use crate::error::{LazyDomainError, Result};
use crate::types::CheckResult;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Represents a history entry query with its results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// The search query (domain name)
    pub query: String,
    /// Timestamp when the search was performed
    pub timestamp: DateTime<Utc>,
    /// The search results
    pub results: Vec<CheckResult>,
}

impl HistoryEntry {
    /// Creates a new history entry
    pub fn new(query: impl Into<String>, results: Vec<CheckResult>) -> Self {
        HistoryEntry {
            query: query.into(),
            timestamp: Utc::now(),
            results,
        }
    }

    /// Gets the count of results
    pub fn result_count(&self) -> usize {
        self.results.len()
    }

    /// Gets the count of available domains
    pub fn available_count(&self) -> usize {
        self.results
            .iter()
            .filter(|r| r.status == crate::types::CheckStatus::Available)
            .count()
    }
}

/// Cache manager for storing and retrieving search history
#[derive(Debug)]
pub struct HistoryManager {
    /// Path to the cache file
    history_path: PathBuf,
}

impl HistoryManager {
    /// Creates a new history manager
    pub fn new() -> Result<Self> {
        let history_path = Self::get_history_path()?;
        
        // Ensure cache directory exists
        if let Some(parent) = history_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        Ok(HistoryManager { history_path })
    }

    /// Gets the path to the cache file
    fn get_history_path() -> Result<PathBuf> {
        dirs::config_dir()
            .map(|p| p.join(APP_NAME).join("search_history.json"))
            .ok_or_else(|| {
                LazyDomainError::ConfigError("Could not determine config directory".to_string())
            })
    }

    /// Loads all history entryes from disk
    pub fn load(&self) -> Result<Vec<HistoryEntry>> {
        if !self.history_path.exists() {
            return Ok(Vec::new());
        }

        let content = std::fs::read_to_string(&self.history_path)?;
        
        // Handle empty file or whitespace-only content
        if content.trim().is_empty() {
            return Ok(Vec::new());
        }

        let searches: Vec<HistoryEntry> = serde_json::from_str(&content)
            .map_err(|e| LazyDomainError::ConfigError(format!("Failed to parse history: {}", e)))?;

        Ok(searches)
    }

    /// Saves all history entryes to disk
    fn save(&self, searches: &[HistoryEntry]) -> Result<()> {
        let content = serde_json::to_string_pretty(searches)
            .map_err(|e| LazyDomainError::ConfigError(format!("Failed to serialize history: {}", e)))?;

        std::fs::write(&self.history_path, content)?;

        Ok(())
    }

    /// Adds a new search to the cache
    pub fn add_search(&self, query: impl Into<String>, results: Vec<CheckResult>) -> Result<()> {
        let mut searches = self.load()?;
        let history_entry = HistoryEntry::new(query, results);
        
        // Add to beginning of list (most recent first)
        searches.insert(0, history_entry);

        // Limit cache size to prevent unbounded growth (keep last 100 searches)
        const MAX_HISTORY_SIZE: usize = 100;
        if searches.len() > MAX_HISTORY_SIZE {
            searches.truncate(MAX_HISTORY_SIZE);
        }

        self.save(&searches)?;

        Ok(())
    }

    /// Clears all history entryes
    pub fn clear(&self) -> Result<()> {
        if self.history_path.exists() {
            std::fs::remove_file(&self.history_path)?;
        }
        Ok(())
    }

    /// Gets the total number of history entryes
    #[allow(dead_code)]
    pub fn count(&self) -> Result<usize> {
        Ok(self.load()?.len())
    }

    /// Finds a history entry by query
    pub fn find_by_query(&self, query: &str) -> Result<Option<HistoryEntry>> {
        let searches = self.load()?;
        Ok(searches.into_iter().find(|s| s.query.eq_ignore_ascii_case(query)))
    }

    /// Deletes a specific history entry by index
    pub fn delete_by_index(&self, index: usize) -> Result<()> {
        let mut searches = self.load()?;
        
        if index < searches.len() {
            searches.remove(index);
            self.save(&searches)?;
        }
        
        Ok(())
    }
}

impl Default for HistoryManager {
    fn default() -> Self {
        Self::new().expect("Failed to create history manager")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CheckStatus;

    fn create_test_result(domain: &str, tld: &str, status: CheckStatus) -> CheckResult {
        CheckResult {
            domain: domain.to_string(),
            tld: tld.to_string(),
            status,
            registrar: None,
            expiry_date: None,
            error_message: None,
            checked_at: Utc::now(),
        }
    }

    #[test]
    fn test_history_entry_creation() {
        let results = vec![
            create_test_result("example", "com", CheckStatus::Taken),
            create_test_result("example", "io", CheckStatus::Available),
        ];

        let history_entry = HistoryEntry::new("example", results.clone());

        assert_eq!(cached.query, "example");
        assert_eq!(cached.result_count(), 2);
        assert_eq!(cached.available_count(), 1);
    }

    #[test]
    fn test_history_entry_available_count() {
        let results = vec![
            create_test_result("test", "com", CheckStatus::Taken),
            create_test_result("test", "io", CheckStatus::Available),
            create_test_result("test", "net", CheckStatus::Available),
            create_test_result("test", "org", CheckStatus::Error),
        ];

        let history_entry = HistoryEntry::new("test", results);

        assert_eq!(cached.result_count(), 4);
        assert_eq!(cached.available_count(), 2);
    }
}
