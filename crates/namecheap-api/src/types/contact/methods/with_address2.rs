//! Method to set optional second address line

use crate::types::contact::Contact;

impl Contact {
    /// Set optional second address line
    ///
    /// # Arguments
    ///
    /// * `address2` - Additional address line (e.g., apartment number)
    ///
    /// # Returns
    ///
    /// Updated Contact instance with address2 field set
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
    /// ).with_address2("Apt 4B".to_string());
    ///
    /// assert_eq!(contact.address2, Some("Apt 4B".to_string()));
    /// ```
    pub fn with_address2(mut self, address2: String) -> Self {
        self.address2 = Some(address2);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sets_address2() {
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
        )
        .with_address2("Apt 4B".to_string());

        assert_eq!(contact.address2, Some("Apt 4B".to_string()));
    }

    #[test]
    fn test_address2_is_none_by_default() {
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

        assert_eq!(contact.address2, None);
    }
}
