use crate::client::NamecheapClient;
use crate::error::{Error, Result};
use crate::types::{Contact, Domain, RegistrationResult};
use quick_xml::de::from_str;
use serde::Deserialize;

/// Register a new domain
///
/// # Arguments
///
/// * `client` - The Namecheap API client
/// * `domain_name` - The domain name to register
/// * `years` - Number of years to register for
/// * `registrant_contact` - Registrant contact information
/// * `tech_contact` - Technical contact information
/// * `admin_contact` - Administrative contact information
/// * `billing_contact` - Billing contact information (optional, uses registrant if not provided)
/// * `whois_guard` - Whether to enable WHOIS guard
///
/// # Returns
///
/// Registration result with transaction details
///
/// # Errors
///
/// Returns an error if the API request fails or if the domain cannot be registered
///
/// # Example
///
/// ```no_run
/// use namecheap_api::client::{NamecheapClient, Environment};
/// use namecheap_api::types::Contact;
/// use namecheap_api::domains;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let client = NamecheapClient::new(
///     "apiuser".to_string(),
///     "apikey".to_string(),
///     "username".to_string(),
///     "1.2.3.4".to_string(),
///     Environment::Sandbox,
/// );
///
/// let contact = Contact::new(
///     "John".to_string(),
///     "Doe".to_string(),
///     "123 Main St".to_string(),
///     "City".to_string(),
///     "State".to_string(),
///     "12345".to_string(),
///     "US".to_string(),
///     "+1.1234567890".to_string(),
///     "john@example.com".to_string(),
/// );
///
/// let result = domains::create(
///     &client,
///     "example.com",
///     1,
///     &contact,
///     &contact,
///     &contact,
///     None,
///     true,
/// ).await?;
/// # Ok(())
/// # }
/// ```
#[allow(clippy::too_many_arguments)]
pub async fn create(
    client: &NamecheapClient,
    domain_name: &str,
    years: u32,
    registrant_contact: &Contact,
    tech_contact: &Contact,
    admin_contact: &Contact,
    billing_contact: Option<&Contact>,
    whois_guard: bool,
) -> Result<RegistrationResult> {
    let billing = billing_contact.unwrap_or(registrant_contact);
    
    // Create owned strings for numeric values
    let years_str = years.to_string();

    let mut params = vec![
        ("DomainName", domain_name),
        ("Years", years_str.as_str()),
        ("RegistrantFirstName", &registrant_contact.first_name),
        ("RegistrantLastName", &registrant_contact.last_name),
        ("RegistrantAddress1", &registrant_contact.address1),
        ("RegistrantCity", &registrant_contact.city),
        ("RegistrantStateProvince", &registrant_contact.state_province),
        ("RegistrantPostalCode", &registrant_contact.postal_code),
        ("RegistrantCountry", &registrant_contact.country),
        ("RegistrantPhone", &registrant_contact.phone),
        ("RegistrantEmailAddress", &registrant_contact.email),
        ("TechFirstName", &tech_contact.first_name),
        ("TechLastName", &tech_contact.last_name),
        ("TechAddress1", &tech_contact.address1),
        ("TechCity", &tech_contact.city),
        ("TechStateProvince", &tech_contact.state_province),
        ("TechPostalCode", &tech_contact.postal_code),
        ("TechCountry", &tech_contact.country),
        ("TechPhone", &tech_contact.phone),
        ("TechEmailAddress", &tech_contact.email),
        ("AdminFirstName", &admin_contact.first_name),
        ("AdminLastName", &admin_contact.last_name),
        ("AdminAddress1", &admin_contact.address1),
        ("AdminCity", &admin_contact.city),
        ("AdminStateProvince", &admin_contact.state_province),
        ("AdminPostalCode", &admin_contact.postal_code),
        ("AdminCountry", &admin_contact.country),
        ("AdminPhone", &admin_contact.phone),
        ("AdminEmailAddress", &admin_contact.email),
        ("AuxBillingFirstName", &billing.first_name),
        ("AuxBillingLastName", &billing.last_name),
        ("AuxBillingAddress1", &billing.address1),
        ("AuxBillingCity", &billing.city),
        ("AuxBillingStateProvince", &billing.state_province),
        ("AuxBillingPostalCode", &billing.postal_code),
        ("AuxBillingCountry", &billing.country),
        ("AuxBillingPhone", &billing.phone),
        ("AuxBillingEmailAddress", &billing.email),
        (
            "AddFreeWhoisguard",
            if whois_guard { "yes" } else { "no" },
        ),
        ("WGEnabled", if whois_guard { "yes" } else { "no" }),
    ];

    // Add optional address2 fields if present
    // Collect all address2 values first
    let reg_addr2 = registrant_contact.address2.clone();
    let tech_addr2 = tech_contact.address2.clone();
    let admin_addr2 = admin_contact.address2.clone();
    let billing_addr2 = billing.address2.clone();
    
    if let Some(ref addr2) = reg_addr2 {
        params.push(("RegistrantAddress2", addr2.as_str()));
    }
    if let Some(ref addr2) = tech_addr2 {
        params.push(("TechAddress2", addr2.as_str()));
    }
    if let Some(ref addr2) = admin_addr2 {
        params.push(("AdminAddress2", addr2.as_str()));
    }
    if let Some(ref addr2) = billing_addr2 {
        params.push(("AuxBillingAddress2", addr2.as_str()));
    }

    let url = client.build_url("namecheap.domains.create", &params);
    let response = client.send_request(&url).await?;

    parse_registration_response(&response)
}

/// List all domains in the account
///
/// # Arguments
///
/// * `client` - The Namecheap API client
/// * `page` - Page number for pagination (starts at 1)
/// * `page_size` - Number of results per page
///
/// # Returns
///
/// A vector of Domain objects
///
/// # Errors
///
/// Returns an error if the API request fails
///
/// # Example
///
/// ```no_run
/// use namecheap_api::client::{NamecheapClient, Environment};
/// use namecheap_api::domains;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let client = NamecheapClient::new(
///     "apiuser".to_string(),
///     "apikey".to_string(),
///     "username".to_string(),
///     "1.2.3.4".to_string(),
///     Environment::Sandbox,
/// );
///
/// let domains = domains::list(&client, 1, 100).await?;
/// for domain in domains {
///     println!("{}", domain.name);
/// }
/// # Ok(())
/// # }
/// ```
pub async fn list(client: &NamecheapClient, page: u32, page_size: u32) -> Result<Vec<Domain>> {
    let page_str = page.to_string();
    let page_size_str = page_size.to_string();
    
    let params = vec![
        ("Page", page_str.as_str()),
        ("PageSize", page_size_str.as_str()),
    ];

    let url = client.build_url("namecheap.domains.getList", &params);
    let response = client.send_request(&url).await?;
    
    // Debug: print raw response if DEBUG env var is set
    if std::env::var("DEBUG").is_ok() {
        eprintln!("DEBUG: Raw XML Response:\n{}\n", response);
    }

    parse_domain_list_response(&response)
}

// Helper structs for XML deserialization
#[derive(Debug, Deserialize)]
struct ApiResponse<T> {
    #[serde(rename = "CommandResponse")]
    command_response: T,
}

#[derive(Debug, Deserialize)]
struct DomainCreateResponse {
    #[serde(rename = "DomainCreateResult")]
    result: DomainCreateResult,
}

#[derive(Debug, Deserialize)]
struct DomainCreateResult {
    #[serde(rename = "Domain")]
    domain: String,
    #[serde(rename = "Registered")]
    registered: bool,
    #[serde(rename = "TransactionID")]
    transaction_id: String,
    #[serde(rename = "OrderID")]
    order_id: String,
    #[serde(rename = "ChargedAmount")]
    charged_amount: f64,
    #[serde(rename = "DomainID")]
    domain_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DomainListResponse {
    #[serde(rename = "DomainGetListResult")]
    result: DomainGetListResult,
}

#[derive(Debug, Deserialize)]
struct DomainGetListResult {
    #[serde(rename = "Domain", default)]
    domains: Vec<DomainXml>,
}

#[derive(Debug, Deserialize)]
struct DomainXml {
    #[serde(rename = "@ID")]
    id: String,
    #[serde(rename = "@Name")]
    name: String,
    #[serde(rename = "@User")]
    user: String,
    #[serde(rename = "@Created")]
    created: String,
    #[serde(rename = "@Expires")]
    expires: String,
    #[serde(rename = "@IsLocked")]
    is_locked: bool,
    #[serde(rename = "@AutoRenew")]
    auto_renew: bool,
    #[serde(rename = "@WhoisGuard")]
    whois_guard: String,
    #[serde(rename = "@IsPremium")]
    is_premium: bool,
}

fn parse_registration_response(xml: &str) -> Result<RegistrationResult> {
    let response: ApiResponse<DomainCreateResponse> =
        from_str(xml).map_err(Error::XmlError)?;

    let result = response.command_response.result;
    Ok(RegistrationResult::new(
        result.domain,
        result.registered,
        result.transaction_id,
        result.order_id,
        result.charged_amount,
    )
    .with_domain_id(result.domain_id.unwrap_or_default()))
}

fn parse_domain_list_response(xml: &str) -> Result<Vec<Domain>> {
    let response: ApiResponse<DomainListResponse> =
        from_str(xml).map_err(Error::XmlError)?;

    let domains = response
        .command_response
        .result
        .domains
        .into_iter()
        .map(|d| {
            Domain::new(
                d.id,
                d.name,
                d.user,
                d.created,
                d.expires,
                d.is_locked,
                d.auto_renew,
                d.whois_guard.to_lowercase() == "enabled",
                d.is_premium,
            )
        })
        .collect();

    Ok(domains)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_domain_list() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
        <ApiResponse>
            <CommandResponse Type="namecheap.domains.getList">
                <DomainGetListResult>
                    <Domain ID="123" Name="example.com" User="user" Created="2023-01-01" Expires="2024-01-01" IsLocked="false" AutoRenew="false" WhoisGuard="ENABLED" IsPremium="false" />
                </DomainGetListResult>
            </CommandResponse>
        </ApiResponse>"#;

        let domains = parse_domain_list_response(xml).unwrap();
        assert_eq!(domains.len(), 1);
        assert_eq!(domains[0].name, "example.com");
        assert_eq!(domains[0].whois_guard, true);
    }
}
