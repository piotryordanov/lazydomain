//! # Namecheap API Client
//!
//! A type-safe Rust client for interacting with the Namecheap API.
//!
//! ## Features
//!
//! - Domain registration with contact information and WHOIS protection
//! - Domain listing with pagination support
//! - DNS record retrieval for domains
//! - Comprehensive error handling
//! - Support for both production and sandbox environments
//!
//! ## Quick Start
//!
//! ```no_run
//! use namecheap_api::client::{NamecheapClient, Environment};
//! use namecheap_api::types::Contact;
//! use namecheap_api::{domains, dns};
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! // Create a client
//! let client = NamecheapClient::new(
//!     "apiuser".to_string(),
//!     "apikey".to_string(),
//!     "username".to_string(),
//!     "1.2.3.4".to_string(),
//!     Environment::Sandbox,
//! );
//!
//! // List domains
//! let domains = domains::list(&client, 1, 100).await?;
//! for domain in domains {
//!     println!("Domain: {}", domain.name);
//! }
//!
//! // Get DNS records
//! let records = dns::get_hosts(&client, "example.com").await?;
//! for record in records {
//!     println!("{} {} -> {}", record.name, record.record_type, record.address);
//! }
//!
//! // Register a domain
//! let contact = Contact::new(
//!     "John".to_string(),
//!     "Doe".to_string(),
//!     "123 Main St".to_string(),
//!     "City".to_string(),
//!     "State".to_string(),
//!     "12345".to_string(),
//!     "US".to_string(),
//!     "+1.1234567890".to_string(),
//!     "john@example.com".to_string(),
//! );
//!
//! let result = domains::create(
//!     &client,
//!     "example.com",
//!     1,
//!     &contact,
//!     &contact,
//!     &contact,
//!     None,
//!     true,
//! ).await?;
//! println!("Registered: {} (Transaction: {})", result.domain, result.transaction_id);
//! # Ok(())
//! # }
//! ```

/// Namecheap API client
pub mod client;

/// API constants
pub mod constants;

/// DNS operations
pub mod dns;

/// Domain operations
pub mod domains;

/// Error types
pub mod error;

/// Data types
pub mod types;

// Re-export commonly used types
pub use client::{Environment, NamecheapClient};
pub use error::{Error, Result};
pub use types::{Contact, DnsRecord, Domain, RecordType, RegistrationResult};
