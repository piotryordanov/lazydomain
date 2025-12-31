//! Namecheap API client
//!
//! This module provides the main client for interacting with the Namecheap API,
//! including environment configuration and HTTP request handling.

use crate::constants::{API_URL_PRODUCTION, API_URL_SANDBOX};

pub mod constructors;
pub mod methods;

/// Namecheap API environment
///
/// Specifies whether to use the production or sandbox API endpoint.
///
/// # Examples
///
/// ```
/// use namecheap_api::client::Environment;
///
/// let env = Environment::Sandbox;
/// assert_eq!(env.api_url(), "https://api.sandbox.namecheap.com/xml.response");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    /// Production environment
    Production,
    /// Sandbox environment for testing
    Sandbox,
}

impl Environment {
    /// Get the API URL for this environment
    ///
    /// # Returns
    ///
    /// The base URL for the API environment
    ///
    /// # Examples
    ///
    /// ```
    /// use namecheap_api::client::Environment;
    ///
    /// let prod = Environment::Production;
    /// assert_eq!(prod.api_url(), "https://api.namecheap.com/xml.response");
    /// ```
    pub fn api_url(&self) -> &'static str {
        match self {
            Environment::Production => API_URL_PRODUCTION,
            Environment::Sandbox => API_URL_SANDBOX,
        }
    }
}

/// Namecheap API client
///
/// Main client for making authenticated requests to the Namecheap API.
///
/// # Examples
///
/// ```
/// use namecheap_api::client::{NamecheapClient, Environment};
///
/// let client = NamecheapClient::new(
///     "apiuser".to_string(),
///     "apikey123".to_string(),
///     "username".to_string(),
///     "192.168.1.1".to_string(),
///     Environment::Sandbox,
/// );
/// ```
#[derive(Debug, Clone)]
pub struct NamecheapClient {
    /// API username
    pub(crate) api_user: String,
    /// API key
    pub(crate) api_key: String,
    /// Username
    pub(crate) username: String,
    /// Client IP address
    pub(crate) client_ip: String,
    /// API environment
    pub(crate) environment: Environment,
    /// HTTP client
    pub(crate) http_client: reqwest::Client,
}
