# List all domains in your Namecheap account
# Usage: just namecheap-list [PAGE] [PAGE_SIZE]
# Example: just namecheap-list 1 100

namecheap-list PAGE="1" PAGE_SIZE="100":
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
    
    echo "📋 Listing domains from Namecheap..."
    export PAGE={{PAGE}}
    export PAGE_SIZE={{PAGE_SIZE}}
    cargo run --example list_domains --manifest-path crates/namecheap-api/Cargo.toml
