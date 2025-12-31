/// Integration tests for the Namecheap API client
///
/// Note: These tests require valid Namecheap API credentials and should be run
/// with the sandbox environment. Set the following environment variables:
/// - NAMECHEAP_API_USER
/// - NAMECHEAP_API_KEY
/// - NAMECHEAP_USERNAME
/// - NAMECHEAP_CLIENT_IP

#[cfg(test)]
mod tests {
    use namecheap_api::client::{Environment, NamecheapClient};
    use namecheap_api::types::Contact;
    use namecheap_api::{dns, domains};

    fn get_test_client() -> Option<NamecheapClient> {
        let api_user = std::env::var("NAMECHEAP_API_USER").ok()?;
        let api_key = std::env::var("NAMECHEAP_API_KEY").ok()?;
        let username = std::env::var("NAMECHEAP_USERNAME").ok()?;
        let client_ip = std::env::var("NAMECHEAP_CLIENT_IP").ok()?;

        Some(NamecheapClient::new(
            api_user,
            api_key,
            username,
            client_ip,
            Environment::Sandbox,
        ))
    }

    fn get_test_contact() -> Contact {
        Contact::new(
            "John".to_string(),
            "Doe".to_string(),
            "123 Main St".to_string(),
            "New York".to_string(),
            "NY".to_string(),
            "10001".to_string(),
            "US".to_string(),
            "+1.2125551234".to_string(),
            "john.doe@example.com".to_string(),
        )
    }

    #[tokio::test]
    #[ignore] // Requires API credentials
    async fn test_domain_listing() {
        let client = match get_test_client() {
            Some(c) => c,
            None => {
                println!("Skipping test: API credentials not set");
                return;
            }
        };

        let result = domains::list(&client, 1, 20).await;
        match result {
            Ok(domains) => {
                println!("Found {} domains", domains.len());
                for domain in domains {
                    println!("  - {}", domain.name);
                }
            }
            Err(e) => {
                eprintln!("Error listing domains: {}", e);
                panic!("Domain listing failed");
            }
        }
    }

    #[tokio::test]
    #[ignore] // Requires API credentials and costs money
    async fn test_domain_registration() {
        let client = match get_test_client() {
            Some(c) => c,
            None => {
                println!("Skipping test: API credentials not set");
                return;
            }
        };

        let contact = get_test_contact();
        let test_domain = format!("test-{}.com", uuid::Uuid::new_v4());

        let result = domains::create(
            &client,
            &test_domain,
            1,
            &contact,
            &contact,
            &contact,
            None,
            true,
        )
        .await;

        match result {
            Ok(reg_result) => {
                println!("Registered domain: {}", reg_result.domain);
                println!("Transaction ID: {}", reg_result.transaction_id);
                println!("Order ID: {}", reg_result.order_id);
                println!("Amount charged: ${}", reg_result.charged_amount);
            }
            Err(e) => {
                eprintln!("Error registering domain: {}", e);
                // Note: This test is expected to fail in sandbox without proper setup
            }
        }
    }

    #[tokio::test]
    #[ignore] // Requires API credentials and existing domain
    async fn test_dns_retrieval() {
        let client = match get_test_client() {
            Some(c) => c,
            None => {
                println!("Skipping test: API credentials not set");
                return;
            }
        };

        // Replace with a domain you own in the sandbox environment
        let test_domain =
            std::env::var("TEST_DOMAIN").unwrap_or_else(|_| "example.com".to_string());

        let result = dns::get_hosts(&client, &test_domain).await;
        match result {
            Ok(records) => {
                println!("Found {} DNS records for {}", records.len(), test_domain);
                for record in records {
                    println!(
                        "  {} {} -> {} (TTL: {})",
                        record.name, record.record_type, record.address, record.ttl
                    );
                }
            }
            Err(e) => {
                eprintln!("Error retrieving DNS records: {}", e);
                // Note: This test is expected to fail if the domain doesn't exist
            }
        }
    }
}
