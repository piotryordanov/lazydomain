//! Accessor method for username

use crate::client::NamecheapClient;

impl NamecheapClient {
    /// Get the username
    ///
    /// # Returns
    ///
    /// A reference to the Namecheap account username
    ///
    /// # Examples
    ///
    /// ```
    /// use namecheap_api::client::{NamecheapClient, Environment};
    ///
    /// let client = NamecheapClient::new(
    ///     "apiuser".to_string(),
    ///     "key".to_string(),
    ///     "myusername".to_string(),
    ///     "1.2.3.4".to_string(),
    ///     Environment::Sandbox,
    /// );
    ///
    /// assert_eq!(client.username(), "myusername");
    /// ```
    pub fn username(&self) -> &str {
        &self.username
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Environment;

    #[test]
    fn test_returns_username() {
        let client = NamecheapClient::new(
            "apiuser".to_string(),
            "key".to_string(),
            "myusername".to_string(),
            "1.2.3.4".to_string(),
            Environment::Sandbox,
        );

        assert_eq!(client.username(), "myusername");
    }
}
