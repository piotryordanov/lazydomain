---
task_id: TASK_001
title: Create Namecheap API Client Crate
project: lazydomain
created: "2024-12-31"
---

# TASK_001: Create Namecheap API Client Crate

## Summary

Create a standalone Rust crate `namecheap-api` that provides a type-safe client for interacting with the Namecheap API. This crate will implement the three core API methods needed by the domain-cli Python scripts: domain registration, domain listing, and DNS record retrieval. The crate will follow the existing implementation pattern from the floris-xlx/namecheap crate but complete the missing functionality, using reqwest for HTTP requests and XML parsing for responses.

## Goals

- Create a new crate `namecheap-api` with proper Cargo.toml configuration following kebab-case naming
- Implement `NamecheapClient` struct with authentication and environment (sandbox/production) support
- Implement `domains.create()` method for domain registration with contact information and WHOIS protection
- Implement `domains.list()` method to retrieve all domains in the account with pagination support
- Implement `dns.get_hosts()` method to retrieve DNS records for a specific domain
- Provide comprehensive error handling using thiserror for library errors
- Include complete documentation for all public APIs following Rust documentation standards
- Write unit tests for all public functions in separate test files

## File System Diff

```
lazydomain/
├── Cargo.toml                              # ~ Add namecheap-api to workspace members
├── + namecheap-api/
│   ├── Cargo.toml                          # + New crate with dependencies: reqwest, serde, xml-rs, thiserror, tokio
│   ├── src/
│   │   ├── lib.rs                          # + Minimal re-exports and module declarations
│   │   ├── constants.rs                    # + API URLs (production/sandbox)
│   │   ├── error/
│   │   │   ├── mod.rs                      # + Error enum definition
│   │   │   └── traits/
│   │   │       ├── mod.rs
│   │   │       ├── display.rs              # + impl Display for Error
│   │   │       └── from.rs                 # + impl From<reqwest::Error> for Error
│   │   ├── types/
│   │   │   ├── mod.rs
│   │   │   ├── contact/
│   │   │   │   ├── mod.rs                  # + Contact struct definition
│   │   │   │   └── constructors/
│   │   │   │       ├── mod.rs
│   │   │   │       └── new.rs              # + impl Contact::new()
│   │   │   ├── domain/
│   │   │   │   ├── mod.rs                  # + Domain struct definition
│   │   │   │   └── traits/
│   │   │   │       ├── mod.rs
│   │   │   │       └── from_xml.rs         # + Parse from XML response
│   │   │   ├── dns_record/
│   │   │   │   ├── mod.rs                  # + DnsRecord struct definition
│   │   │   │   └── traits/
│   │   │   │       ├── mod.rs
│   │   │   │       └── from_xml.rs         # + Parse from XML response
│   │   │   └── registration_result/
│   │   │       ├── mod.rs                  # + RegistrationResult struct definition
│   │   │       └── traits/
│   │   │           ├── mod.rs
│   │   │           └── from_xml.rs         # + Parse from XML response
│   │   ├── client/
│   │   │   ├── mod.rs                      # + NamecheapClient struct definition
│   │   │   ├── constructors/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── new.rs                  # + impl NamecheapClient::new()
│   │   │   │   └── tests/
│   │   │   │       ├── mod.rs
│   │   │   │       └── new.test_creates_client.rs
│   │   │   └── methods/
│   │   │       ├── mod.rs
│   │   │       ├── build_url.rs            # + Builds API request URL with auth params
│   │   │       ├── send_request.rs         # + Sends HTTP request and parses XML
│   │   │       └── tests/
│   │   │           ├── mod.rs
│   │   │           ├── build_url.test_sandbox.rs
│   │   │           ├── build_url.test_production.rs
│   │   │           └── send_request.test_xml_parsing.rs
│   │   ├── domains/
│   │   │   ├── mod.rs                      # + Re-exports for domains module
│   │   │   ├── create.rs                   # + Register domain function
│   │   │   ├── list.rs                     # + List domains function
│   │   │   └── tests/
│   │   │       ├── mod.rs
│   │   │       ├── create.test_registration.rs
│   │   │       └── list.test_pagination.rs
│   │   └── dns/
│   │       ├── mod.rs                      # + Re-exports for dns module
│   │       ├── get_hosts.rs                # + Get DNS records function
│   │       └── tests/
│   │           ├── mod.rs
│   │           └── get_hosts.test_record_parsing.rs
│   └── tests/
│       └── integration/
│           ├── mod.rs
│           ├── test_domain_registration.rs # + End-to-end registration test
│           ├── test_domain_listing.rs      # + End-to-end listing test
│           └── test_dns_retrieval.rs       # + End-to-end DNS test
```

## Lessons Learned

## Validation

- `cargo build --release -p namecheap-api` - Crate builds without errors
- `cargo test -p namecheap-api` - All unit and integration tests pass
- `cargo doc -p namecheap-api --no-deps --open` - Documentation builds and displays correctly
- `cargo clippy -p namecheap-api -- -D warnings` - No clippy warnings
- `just dev` - Main lazydomain project still runs without breaking
