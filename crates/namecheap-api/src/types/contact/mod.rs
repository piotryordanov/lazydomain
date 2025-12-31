use serde::{Deserialize, Serialize};

/// Contact information for domain registration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    /// First name
    pub first_name: String,
    /// Last name
    pub last_name: String,
    /// Street address
    pub address1: String,
    /// Optional additional address line
    pub address2: Option<String>,
    /// City
    pub city: String,
    /// State or province
    pub state_province: String,
    /// Postal code
    pub postal_code: String,
    /// Country code (ISO 3166-1 alpha-2)
    pub country: String,
    /// Phone number
    pub phone: String,
    /// Email address
    pub email: String,
}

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

    /// Set optional second address line
    pub fn with_address2(mut self, address2: String) -> Self {
        self.address2 = Some(address2);
        self
    }
}
