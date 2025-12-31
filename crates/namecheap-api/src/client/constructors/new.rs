//! Constructor for creating new NamecheapClient instances

use crate::client::{Environment, NamecheapClient};

impl NamecheapClient {
    /// Create a new Namecheap API client
    ///
    /// # Arguments
    ///
    /// * `api_user` - API username from Namecheap account
    /// * `api_key` - API key from Namecheap account
    /// * `username` - Namecheap account username
    /// * `client_ip` - IP address whitelisted for API access
    /// * `environment` - API environment (Production or Sandbox)
    ///
    /// # Returns
    ///
    /// A new NamecheapClient instance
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
    /// assert_eq!(client.api_user(), "apiuser");
    /// ```
    pub fn new(
        api_user: String,
        api_key: String,
        username: String,
        client_ip: String,
        environment: Environment,
    ) -> Self {
        Self {
            api_user,
            api_key,
            username,
            client_ip,
            environment,
            http_client: reqwest::Client::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_creates_client() {
        let client = NamecheapClient::new(
            "test_user".to_string(),
            "test_key".to_string(),
            "test_username".to_string(),
            "192.168.1.1".to_string(),
            Environment::Sandbox,
        );

        assert_eq!(client.api_user(), "test_user");
        assert_eq!(client.username(), "test_username");
        assert_eq!(client.client_ip(), "192.168.1.1");
        assert_eq!(client.environment(), Environment::Sandbox);
    }
}
