use crate::client::NamecheapClient;
use crate::error::{Error, Result};
use crate::types::{DnsRecord, RecordType};
use quick_xml::de::from_str;
use serde::Deserialize;

/// Get DNS host records for a domain
///
/// # Arguments
///
/// * `client` - The Namecheap API client
/// * `domain_name` - The domain name to retrieve DNS records for (e.g., "example.com")
///
/// # Returns
///
/// A vector of DNS records for the domain
///
/// # Errors
///
/// Returns an error if the API request fails or if DNS records cannot be retrieved
///
/// # Example
///
/// ```no_run
/// use namecheap_api::client::{NamecheapClient, Environment};
/// use namecheap_api::dns;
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
/// let records = dns::get_hosts(&client, "example.com").await?;
/// for record in records {
///     println!("{} {} -> {}", record.name, record.record_type, record.address);
/// }
/// # Ok(())
/// # }
/// ```
pub async fn get_hosts(client: &NamecheapClient, domain_name: &str) -> Result<Vec<DnsRecord>> {
    // Split domain into SLD (second-level domain) and TLD (top-level domain)
    let parts: Vec<&str> = domain_name.split('.').collect();
    if parts.len() < 2 {
        return Err(Error::ConfigError(format!(
            "Invalid domain name format: {}",
            domain_name
        )));
    }

    let tld = parts.last().unwrap();
    let sld = parts[parts.len() - 2];

    let params = vec![("SLD", sld), ("TLD", tld)];

    let url = client.build_url("namecheap.domains.dns.getHosts", &params);
    let response = client.send_request(&url).await?;

    parse_dns_response(&response)
}

// Helper structs for XML deserialization
#[derive(Debug, Deserialize)]
struct ApiResponse<T> {
    #[serde(rename = "CommandResponse")]
    command_response: T,
}

#[derive(Debug, Deserialize)]
struct DnsGetHostsResponse {
    #[serde(rename = "DomainDNSGetHostsResult")]
    result: DomainDnsGetHostsResult,
}

#[derive(Debug, Deserialize)]
struct DomainDnsGetHostsResult {
    #[serde(rename = "host", default)]
    hosts: Vec<HostXml>,
}

#[derive(Debug, Deserialize)]
struct HostXml {
    #[serde(rename = "@Type")]
    record_type: String,
    #[serde(rename = "@Name")]
    name: String,
    #[serde(rename = "@Address")]
    address: String,
    #[serde(rename = "@MXPref")]
    mx_pref: Option<String>,
    #[serde(rename = "@TTL")]
    ttl: String,
}

fn parse_dns_response(xml: &str) -> Result<Vec<DnsRecord>> {
    let response: ApiResponse<DnsGetHostsResponse> =
        from_str(xml).map_err(Error::XmlError)?;

    let records = response
        .command_response
        .result
        .hosts
        .into_iter()
        .map(|h| {
            let record_type = h
                .record_type
                .parse::<RecordType>()
                .unwrap_or(RecordType::A);

            let ttl = h.ttl.parse::<u32>().unwrap_or(1800);

            let mut record = DnsRecord::new(record_type, h.name, h.address, ttl);

            if let Some(mx_pref_str) = h.mx_pref {
                if let Ok(mx_pref) = mx_pref_str.parse::<u32>() {
                    record = record.with_mx_priority(mx_pref);
                }
            }

            record
        })
        .collect();

    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_dns_records() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
        <ApiResponse>
            <CommandResponse Type="namecheap.domains.dns.getHosts">
                <DomainDNSGetHostsResult Domain="example.com">
                    <host Type="A" Name="@" Address="192.168.1.1" MXPref="10" TTL="1800" />
                    <host Type="CNAME" Name="www" Address="example.com" MXPref="10" TTL="1800" />
                </DomainDNSGetHostsResult>
            </CommandResponse>
        </ApiResponse>"#;

        let records = parse_dns_response(xml).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].record_type, RecordType::A);
        assert_eq!(records[0].name, "@");
        assert_eq!(records[0].address, "192.168.1.1");
        assert_eq!(records[1].record_type, RecordType::CNAME);
        assert_eq!(records[1].name, "www");
    }

    #[test]
    fn test_invalid_domain_name() {
        let client = crate::client::NamecheapClient::new(
            "test".to_string(),
            "test".to_string(),
            "test".to_string(),
            "1.2.3.4".to_string(),
            crate::client::Environment::Sandbox,
        );

        let result = tokio_test::block_on(get_hosts(&client, "invalid"));
        assert!(result.is_err());
    }
}
