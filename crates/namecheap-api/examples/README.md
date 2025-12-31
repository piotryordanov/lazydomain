# Namecheap API Examples

This directory contains example programs demonstrating how to use the `namecheap-api` crate.

## Setup

Before running any examples, you need to set the following environment variables:

```bash
export NAMECHEAP_API_USER=your_api_user
export NAMECHEAP_API_KEY=your_api_key
export NAMECHEAP_USERNAME=your_username
export NAMECHEAP_CLIENT_IP=your_whitelisted_ip
export NAMECHEAP_ENV=sandbox  # or "production"
```

You can get these credentials from your Namecheap account:
1. Log in to Namecheap
2. Go to Profile → Tools → API Access
3. Enable API access and whitelist your IP address

## Examples

### List Domains

List all domains in your Namecheap account:

```bash
# Using cargo directly
cargo run --example list_domains

# With pagination
PAGE=1 PAGE_SIZE=20 cargo run --example list_domains

# Using just command
just namecheap-list
just namecheap-list 1 20
```

### Get DNS Records

Get DNS records for a specific domain:

```bash
# Using cargo directly
DOMAIN_NAME=example.com cargo run --example get_dns

# Using just command
just namecheap-dns example.com
```

## Environment Variables

### Required

- `NAMECHEAP_API_USER` - Your API username
- `NAMECHEAP_API_KEY` - Your API key
- `NAMECHEAP_USERNAME` - Your Namecheap account username
- `NAMECHEAP_CLIENT_IP` - Your whitelisted IP address

### Optional

- `NAMECHEAP_ENV` - Environment to use (`sandbox` or `production`, defaults to `sandbox`)
- `PAGE` - Page number for pagination (defaults to `1`)
- `PAGE_SIZE` - Number of results per page (defaults to `100`)
- `DOMAIN_NAME` - Domain name for DNS operations

## Using Just Commands

The project includes convenient `just` commands for running these examples:

```bash
# List all domains
just namecheap-list

# List domains with custom pagination
just namecheap-list 2 50

# Get DNS records for a domain
just namecheap-dns example.com
```

See `just help` for a complete list of available commands.
