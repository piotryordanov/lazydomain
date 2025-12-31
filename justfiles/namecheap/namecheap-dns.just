# Get DNS records for a domain
# Usage: just namecheap-dns <DOMAIN>
# Example: just namecheap-dns example.com

namecheap-dns DOMAIN:
    #!/usr/bin/env bash
    set -euo pipefail
    
    # Load .env file if it exists
    if [ -f .env ]; then
        set -a
        source .env
        set +a
    fi
    
    # Check for required environment variables
    if [ -z "${NAMECHEAP_API_USER:-}" ]; then
        echo "❌ Error: NAMECHEAP_API_USER environment variable not set"
        echo "💡 Tip: Copy .env.example to .env and fill in your credentials"
        exit 1
    fi
    if [ -z "${NAMECHEAP_API_KEY:-}" ]; then
        echo "❌ Error: NAMECHEAP_API_KEY environment variable not set"
        echo "💡 Tip: Copy .env.example to .env and fill in your credentials"
        exit 1
    fi
    if [ -z "${NAMECHEAP_USERNAME:-}" ]; then
        echo "❌ Error: NAMECHEAP_USERNAME environment variable not set"
        echo "💡 Tip: Copy .env.example to .env and fill in your credentials"
        exit 1
    fi
    if [ -z "${NAMECHEAP_CLIENT_IP:-}" ]; then
        echo "❌ Error: NAMECHEAP_CLIENT_IP environment variable not set"
        echo "💡 Tip: Copy .env.example to .env and fill in your credentials"
        exit 1
    fi
    
    echo "🌐 Fetching DNS records for {{DOMAIN}}..."
    export DOMAIN_NAME={{DOMAIN}}
    cargo run --example get_dns --manifest-path crates/namecheap-api/Cargo.toml
