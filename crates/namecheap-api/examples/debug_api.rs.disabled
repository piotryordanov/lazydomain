/// Debug example to see raw API responses
use namecheap_api::client::{Environment, NamecheapClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_user = std::env::var("NAMECHEAP_API_USER")?;
    let api_key = std::env::var("NAMECHEAP_API_KEY")?;
    let username = std::env::var("NAMECHEAP_USERNAME")?;
    let client_ip = std::env::var("NAMECHEAP_CLIENT_IP")?;

    let env_str = std::env::var("NAMECHEAP_ENV").unwrap_or_else(|_| "sandbox".to_string());
    let environment = match env_str.to_lowercase().as_str() {
        "production" => Environment::Production,
        _ => Environment::Sandbox,
    };

    println!("🔧 Using environment: {:?}", environment);
    println!("🔧 API User: {}", api_user);
    println!("🔧 Username: {}", username);
    println!("🔧 Client IP: {}", client_ip);

    let client = NamecheapClient::new(api_user, api_key, username, client_ip, environment);

    // Build URL and make request
    let url = client.build_url("namecheap.domains.getList", &[("Page", "1"), ("PageSize", "20")]);
    println!("\n📡 Request URL (without API key):");
    println!("{}", url.replace(&std::env::var("NAMECHEAP_API_KEY")?, "***HIDDEN***"));

    println!("\n📋 Sending request...\n");
    
    match client.send_request(&url).await {
        Ok(response) => {
            println!("✅ Raw XML Response:");
            println!("{}", response);
        }
        Err(e) => {
            println!("❌ Request failed: {}", e);
        }
    }

    Ok(())
}
