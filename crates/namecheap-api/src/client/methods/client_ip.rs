//! Accessor method for client IP

use crate::client::NamecheapClient;

impl NamecheapClient {
    /// Get the client IP
    ///
    /// # Returns
    ///
    /// A reference to the whitelisted client IP address
    ///
    /// # Examples
    ///
    /// ```
    /// use namecheap_api::client::{NamecheapClient, Environment};
    ///
    /// let client = NamecheapClient::new(
    ///     "apiuser".to_string(),
    ///     "key".to_string(),
    ///     "username".to_string(),
    ///     "192.168.1.1".to_string(),
    ///     Environment::Sandbox,
    /// );
    ///
    /// assert_eq!(client.client_ip(), "192.168.1.1");
    /// ```
    pub fn client_ip(&self) -> &str {
        &self.client_ip
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Environment;

    #[test]
    fn test_returns_client_ip() {
        let client = NamecheapClient::new(
            "apiuser".to_string(),
            "key".to_string(),
            "username".to_string(),
            "192.168.1.1".to_string(),
            Environment::Sandbox,
        );

        assert_eq!(client.client_ip(), "192.168.1.1");
    }
}
