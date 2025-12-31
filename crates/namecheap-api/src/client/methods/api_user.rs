//! Accessor method for API user

use crate::client::NamecheapClient;

impl NamecheapClient {
    /// Get the API user
    ///
    /// # Returns
    ///
    /// A reference to the API username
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
    ///     "1.2.3.4".to_string(),
    ///     Environment::Sandbox,
    /// );
    ///
    /// assert_eq!(client.api_user(), "apiuser");
    /// ```
    pub fn api_user(&self) -> &str {
        &self.api_user
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Environment;

    #[test]
    fn test_returns_api_user() {
        let client = NamecheapClient::new(
            "test_user".to_string(),
            "key".to_string(),
            "username".to_string(),
            "1.2.3.4".to_string(),
            Environment::Sandbox,
        );

        assert_eq!(client.api_user(), "test_user");
    }
}
