//! Domain information from the Namecheap API

use serde::{Deserialize, Serialize};

pub mod constructors;

/// Domain information from the Namecheap API
///
/// Represents a domain registered through Namecheap with all
/// associated metadata including dates, flags, and ownership information.
///
/// # Examples
///
/// ```
/// use namecheap_api::types::Domain;
///
/// let domain = Domain::new(
///     "12345".to_string(),
///     "example.com".to_string(),
///     "user123".to_string(),
///     "2024-01-01".to_string(),
///     "2025-01-01".to_string(),
///     false,
///     true,
///     true,
///     false,
/// );
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Domain {
    /// Domain ID
    pub id: String,
    /// Domain name
    pub name: String,
    /// User who owns the domain
    pub user: String,
    /// Creation date
    pub created: String,
    /// Expiration date
    pub expires: String,
    /// Whether the domain is locked
    pub is_locked: bool,
    /// Whether auto-renew is enabled
    pub auto_renew: bool,
    /// Whether WHOIS guard is enabled
    pub whois_guard: bool,
    /// Whether the domain is premium
    pub is_premium: bool,
}
