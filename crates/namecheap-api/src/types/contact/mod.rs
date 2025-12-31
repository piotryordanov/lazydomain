//! Contact information for domain registration

use serde::{Deserialize, Serialize};

pub mod constructors;
pub mod methods;

/// Contact information for domain registration
///
/// Contains all required information for registering a domain through
/// the Namecheap API, including personal details and address information.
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
/// ```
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
