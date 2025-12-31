//! Method to build API request URLs

use crate::client::NamecheapClient;

impl NamecheapClient {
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
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// // This is an internal method used by the crate
    /// // See domains::list() or dns::get_hosts() for public API examples
    /// ```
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Environment;
    use crate::constants::{API_URL_PRODUCTION, API_URL_SANDBOX};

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
