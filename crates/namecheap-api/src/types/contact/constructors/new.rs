//! Constructor for creating new Contact instances

use crate::types::contact::Contact;

impl Contact {
    /// Create a new Contact instance
    ///
    /// # Arguments
    ///
    /// * `first_name` - First name
    /// * `last_name` - Last name
    /// * `address1` - Street address
    /// * `city` - City
    /// * `state_province` - State or province
    /// * `postal_code` - Postal code
    /// * `country` - Country code (ISO 3166-1 alpha-2)
    /// * `phone` - Phone number
    /// * `email` - Email address
    ///
    /// # Returns
    ///
    /// A new Contact instance
    ///
    /// # Examples
    ///
    /// ```
    /// use namecheap_api::types::Contact;
    ///
    /// let contact = Contact::new(
    ///     "John".to_string(),
    ///     "Doe".to_string(),
    ///     "123 Main St".to_string(),
    ///     "New York".to_string(),
    ///     "NY".to_string(),
    ///     "10001".to_string(),
    ///     "US".to_string(),
    ///     "+1.2125551234".to_string(),
    ///     "john@example.com".to_string(),
    /// );
    /// assert_eq!(contact.first_name, "John");
    /// assert_eq!(contact.email, "john@example.com");
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        first_name: String,
        last_name: String,
        address1: String,
        city: String,
        state_province: String,
        postal_code: String,
        country: String,
        phone: String,
        email: String,
    ) -> Self {
        Self {
            first_name,
            last_name,
            address1,
            address2: None,
            city,
            state_province,
            postal_code,
            country,
            phone,
            email,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_creates_contact() {
        let contact = Contact::new(
            "John".to_string(),
            "Doe".to_string(),
            "123 Main St".to_string(),
            "New York".to_string(),
            "NY".to_string(),
            "10001".to_string(),
            "US".to_string(),
            "+1.2125551234".to_string(),
            "john@example.com".to_string(),
        );

        assert_eq!(contact.first_name, "John");
        assert_eq!(contact.last_name, "Doe");
        assert_eq!(contact.address1, "123 Main St");
        assert_eq!(contact.address2, None);
        assert_eq!(contact.city, "New York");
        assert_eq!(contact.state_province, "NY");
        assert_eq!(contact.postal_code, "10001");
        assert_eq!(contact.country, "US");
        assert_eq!(contact.phone, "+1.2125551234");
        assert_eq!(contact.email, "john@example.com");
    }
}
