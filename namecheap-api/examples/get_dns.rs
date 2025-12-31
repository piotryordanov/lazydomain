/// Example: Get DNS records for a domain
///
/// Usage:
/// ```sh
/// export NAMECHEAP_API_USER=your_api_user
/// export NAMECHEAP_API_KEY=your_api_key
/// export NAMECHEAP_USERNAME=your_username
/// export NAMECHEAP_CLIENT_IP=your_whitelisted_ip
/// export DOMAIN_NAME=example.com
/// cargo run --example get_dns
/// ```

use namecheap_api::client::{Environment, NamecheapClient};
use namecheap_api::dns;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read credentials from environment variables
    let api_user = std::env::var("NAMECHEAP_API_USER")
        .expect("NAMECHEAP_API_USER environment variable not set");
    let api_key = std::env::var("NAMECHEAP_API_KEY")
        .expect("NAMECHEAP_API_KEY environment variable not set");
    let username = std::env::var("NAMECHEAP_USERNAME")
        .expect("NAMECHEAP_USERNAME environment variable not set");
    let client_ip = std::env::var("NAMECHEAP_CLIENT_IP")
        .expect("NAMECHEAP_CLIENT_IP environment variable not set");
    let domain_name = std::env::var("DOMAIN_NAME")
        .expect("DOMAIN_NAME environment variable not set (e.g., example.com)");

    // Determine environment (defaults to sandbox)
    let env_str = std::env::var("NAMECHEAP_ENV").unwrap_or_else(|_| "sandbox".to_string());
    let environment = match env_str.to_lowercase().as_str() {
        "production" => Environment::Production,
        _ => Environment::Sandbox,
    };

    println!("🔧 Using environment: {:?}", environment);

    // Create client
    let client = NamecheapClient::new(api_user, api_key, username, client_ip, environment);

    println!("📋 Fetching DNS records for {}...", domain_name);

    match dns::get_hosts(&client, &domain_name).await {
        Ok(records) => {
            println!("\n✅ Found {} DNS records:\n", records.len());
            for record in records {
                println!("  • {} {} -> {}", 
                    record.name, 
                    record.record_type, 
                    record.address
                );
                println!("    TTL: {} seconds", record.ttl);
                if let Some(mx_pref) = record.mx_pref {
                    println!("    MX Priority: {}", mx_pref);
                }
                println!();
            }
        }
        Err(e) => {
            eprintln!("❌ Error fetching DNS records: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}
