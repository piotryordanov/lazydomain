use serde::{Deserialize, Serialize};

/// Result of a domain registration operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrationResult {
    /// Domain name that was registered
    pub domain: String,
    /// Whether the registration was successful
    pub registered: bool,
    /// Transaction ID
    pub transaction_id: String,
    /// Order ID
    pub order_id: String,
    /// Charged amount
    pub charged_amount: f64,
    /// Domain ID (if registration was successful)
    pub domain_id: Option<String>,
}

impl RegistrationResult {
    /// Create a new RegistrationResult
    ///
    /// # Arguments
    ///
    /// * `domain` - Domain name that was registered
    /// * `registered` - Whether registration was successful
    /// * `transaction_id` - Transaction ID
    /// * `order_id` - Order ID
    /// * `charged_amount` - Charged amount
    ///
    /// # Returns
    ///
    /// A new RegistrationResult instance
    pub fn new(
        domain: String,
        registered: bool,
        transaction_id: String,
        order_id: String,
        charged_amount: f64,
    ) -> Self {
        Self {
            domain,
            registered,
            transaction_id,
            order_id,
            charged_amount,
            domain_id: None,
        }
    }

    /// Set the domain ID
    pub fn with_domain_id(mut self, domain_id: String) -> Self {
        self.domain_id = Some(domain_id);
        self
    }
}
