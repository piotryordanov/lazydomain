/// Example: List all domains in the Namecheap account
///
/// Usage:
/// ```sh
/// export NAMECHEAP_API_USER=your_api_user
/// export NAMECHEAP_API_KEY=your_api_key
/// export NAMECHEAP_USERNAME=your_username
/// export NAMECHEAP_CLIENT_IP=your_whitelisted_ip
/// cargo run --example list_domains
/// ```
use namecheap_api::client::{Environment, NamecheapClient};
use namecheap_api::domains;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read credentials from environment variables
    let api_user = std::env::var("NAMECHEAP_API_USER")
        .expect("NAMECHEAP_API_USER environment variable not set");
    let api_key =
        std::env::var("NAMECHEAP_API_KEY").expect("NAMECHEAP_API_KEY environment variable not set");
    let username = std::env::var("NAMECHEAP_USERNAME")
        .expect("NAMECHEAP_USERNAME environment variable not set");
    let client_ip = std::env::var("NAMECHEAP_CLIENT_IP")
        .expect("NAMECHEAP_CLIENT_IP environment variable not set");

    // Determine environment (defaults to sandbox)
    let env_str = std::env::var("NAMECHEAP_ENV").unwrap_or_else(|_| "sandbox".to_string());
    let environment = match env_str.to_lowercase().as_str() {
        "production" => Environment::Production,
        _ => Environment::Sandbox,
    };

    println!("🔧 Using environment: {:?}", environment);

    // Create client
    let client = NamecheapClient::new(api_user, api_key, username, client_ip, environment);

    // List domains with pagination
    let page = std::env::var("PAGE")
        .unwrap_or_else(|_| "1".to_string())
        .parse::<u32>()?;
    let page_size = std::env::var("PAGE_SIZE")
        .unwrap_or_else(|_| "100".to_string())
        .parse::<u32>()?;

    println!(
        "📋 Fetching domains (page {}, {} per page)...",
        page, page_size
    );

    match domains::list(&client, page, page_size).await {
        Ok(domain_list) => {
            println!("\n✅ Found {} domains:\n", domain_list.len());
            for domain in domain_list {
                println!("  • {} (ID: {})", domain.name, domain.id);
                println!(
                    "    Created: {} | Expires: {}",
                    domain.created, domain.expires
                );
                println!(
                    "    Locked: {} | Auto-renew: {} | WHOIS Guard: {}",
                    domain.is_locked, domain.auto_renew, domain.whois_guard
                );
                println!();
            }
        }
        Err(e) => {
            eprintln!("❌ Error listing domains: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}
