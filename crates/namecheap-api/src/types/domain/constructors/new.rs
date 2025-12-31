//! Constructor for creating new Domain instances

use crate::types::domain::Domain;

impl Domain {
    /// Parse domain from XML attributes
    ///
    /// # Arguments
    ///
    /// * `id` - Domain ID
    /// * `name` - Domain name
    /// * `user` - Domain owner username
    /// * `created` - Creation date string
    /// * `expires` - Expiration date string
    /// * `is_locked` - Lock status
    /// * `auto_renew` - Auto-renew status
    /// * `whois_guard` - WHOIS guard status
    /// * `is_premium` - Premium domain status
    ///
    /// # Returns
    ///
    /// A new Domain instance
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
    /// assert_eq!(domain.name, "example.com");
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        name: String,
        user: String,
        created: String,
        expires: String,
        is_locked: bool,
        auto_renew: bool,
        whois_guard: bool,
        is_premium: bool,
    ) -> Self {
        Self {
            id,
            name,
            user,
            created,
            expires,
            is_locked,
            auto_renew,
            whois_guard,
            is_premium,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_creates_domain() {
        let domain = Domain::new(
            "12345".to_string(),
            "example.com".to_string(),
            "user123".to_string(),
            "2024-01-01".to_string(),
            "2025-01-01".to_string(),
            false,
            true,
            true,
            false,
        );

        assert_eq!(domain.id, "12345");
        assert_eq!(domain.name, "example.com");
        assert_eq!(domain.user, "user123");
        assert_eq!(domain.created, "2024-01-01");
        assert_eq!(domain.expires, "2025-01-01");
        assert!(!domain.is_locked);
        assert!(domain.auto_renew);
        assert!(domain.whois_guard);
        assert!(!domain.is_premium);
    }
}
