use crate::constants::{API_URL_PRODUCTION, API_URL_SANDBOX};
use crate::error::Result;

/// Namecheap API environment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    /// Production environment
    Production,
    /// Sandbox environment for testing
    Sandbox,
}

impl Environment {
    /// Get the API URL for this environment
    pub fn api_url(&self) -> &'static str {
        match self {
            Environment::Production => API_URL_PRODUCTION,
            Environment::Sandbox => API_URL_SANDBOX,
        }
    }
}

/// Namecheap API client
#[derive(Debug, Clone)]
pub struct NamecheapClient {
    /// API username
    api_user: String,
    /// API key
    api_key: String,
    /// Username
    username: String,
    /// Client IP address
    client_ip: String,
    /// API environment
    environment: Environment,
    /// HTTP client
    http_client: reqwest::Client,
}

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
    /// # Example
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

    /// Build an API request URL with authentication parameters
    ///
    /// # Arguments
    ///
    /// * `command` - The Namecheap API command
    /// * `params` - Additional query parameters
    ///
    /// # Returns
    ///
    /// The complete API URL with all parameters
    pub(crate) fn build_url(&self, command: &str, params: &[(&str, &str)]) -> String {
        let base_url = self.environment.api_url();
        let mut url = format!(
            "{}?ApiUser={}&ApiKey={}&UserName={}&ClientIp={}&Command={}",
            base_url, self.api_user, self.api_key, self.username, self.client_ip, command
        );

        for (key, value) in params {
            url.push_str(&format!("&{}={}", key, urlencoding::encode(value)));
        }

        url
    }

    /// Send an API request and get the response
    ///
    /// # Arguments
    ///
    /// * `url` - The complete API URL
    ///
    /// # Returns
    ///
    /// The API response as a string
    ///
    /// # Errors
    ///
    /// Returns an error if the HTTP request fails
    pub(crate) async fn send_request(&self, url: &str) -> Result<String> {
        let response = self.http_client.get(url).send().await?;
        let text = response.text().await?;
        Ok(text)
    }

    /// Get the API user
    pub fn api_user(&self) -> &str {
        &self.api_user
    }

    /// Get the username
    pub fn username(&self) -> &str {
        &self.username
    }

    /// Get the client IP
    pub fn client_ip(&self) -> &str {
        &self.client_ip
    }

    /// Get the environment
    pub fn environment(&self) -> Environment {
        self.environment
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

    #[test]
    fn test_build_url_sandbox() {
        let client = NamecheapClient::new(
            "user".to_string(),
            "key".to_string(),
            "username".to_string(),
            "1.2.3.4".to_string(),
            Environment::Sandbox,
        );

        let url = client.build_url("namecheap.domains.getList", &[]);
        assert!(url.contains(API_URL_SANDBOX));
        assert!(url.contains("ApiUser=user"));
        assert!(url.contains("ApiKey=key"));
        assert!(url.contains("UserName=username"));
        assert!(url.contains("ClientIp=1.2.3.4"));
        assert!(url.contains("Command=namecheap.domains.getList"));
    }

    #[test]
    fn test_build_url_production() {
        let client = NamecheapClient::new(
            "user".to_string(),
            "key".to_string(),
            "username".to_string(),
            "1.2.3.4".to_string(),
            Environment::Production,
        );

        let url = client.build_url("namecheap.domains.getList", &[]);
        assert!(url.contains(API_URL_PRODUCTION));
    }

    #[test]
    fn test_build_url_with_params() {
        let client = NamecheapClient::new(
            "user".to_string(),
            "key".to_string(),
            "username".to_string(),
            "1.2.3.4".to_string(),
            Environment::Sandbox,
        );

        let url = client.build_url(
            "namecheap.domains.create",
            &[("DomainName", "example.com"), ("Years", "1")],
        );
        assert!(url.contains("DomainName=example.com"));
        assert!(url.contains("Years=1"));
    }
}
