//! Accessor method for environment

use crate::client::{Environment, NamecheapClient};

impl NamecheapClient {
    /// Get the environment
    ///
    /// # Returns
    ///
    /// The API environment (Production or Sandbox)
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
    /// assert_eq!(client.environment(), Environment::Sandbox);
    /// ```
    pub fn environment(&self) -> Environment {
        self.environment
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_returns_environment() {
        let client = NamecheapClient::new(
            "apiuser".to_string(),
            "key".to_string(),
            "username".to_string(),
            "1.2.3.4".to_string(),
            Environment::Sandbox,
        );

        assert_eq!(client.environment(), Environment::Sandbox);
    }

    #[test]
    fn test_returns_production_environment() {
        let client = NamecheapClient::new(
            "apiuser".to_string(),
            "key".to_string(),
            "username".to_string(),
            "1.2.3.4".to_string(),
            Environment::Production,
        );

        assert_eq!(client.environment(), Environment::Production);
    }
}
