use serde::{Deserialize, Serialize};

/// DNS record type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RecordType {
    /// A record (IPv4 address)
    A,
    /// AAAA record (IPv6 address)
    AAAA,
    /// CNAME record (canonical name)
    CNAME,
    /// MX record (mail exchange)
    MX,
    /// TXT record (text)
    TXT,
    /// NS record (nameserver)
    NS,
    /// SRV record (service)
    SRV,
    /// CAA record (certification authority authorization)
    CAA,
}

impl std::fmt::Display for RecordType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RecordType::A => write!(f, "A"),
            RecordType::AAAA => write!(f, "AAAA"),
            RecordType::CNAME => write!(f, "CNAME"),
            RecordType::MX => write!(f, "MX"),
            RecordType::TXT => write!(f, "TXT"),
            RecordType::NS => write!(f, "NS"),
            RecordType::SRV => write!(f, "SRV"),
            RecordType::CAA => write!(f, "CAA"),
        }
    }
}

impl std::str::FromStr for RecordType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "A" => Ok(RecordType::A),
            "AAAA" => Ok(RecordType::AAAA),
            "CNAME" => Ok(RecordType::CNAME),
            "MX" => Ok(RecordType::MX),
            "TXT" => Ok(RecordType::TXT),
            "NS" => Ok(RecordType::NS),
            "SRV" => Ok(RecordType::SRV),
            "CAA" => Ok(RecordType::CAA),
            _ => Err(format!("Unknown record type: {}", s)),
        }
    }
}

/// DNS record information from Namecheap
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecord {
    /// Record type (A, AAAA, CNAME, MX, TXT, etc.)
    pub record_type: RecordType,
    /// Host name (subdomain or @ for root)
    pub name: String,
    /// Record value (IP address, hostname, etc.)
    pub address: String,
    /// MX priority (only for MX records)
    pub mx_pref: Option<u32>,
    /// TTL (Time To Live) in seconds
    pub ttl: u32,
}

impl DnsRecord {
    /// Create a new DNS record
    ///
    /// # Arguments
    ///
    /// * `record_type` - Type of DNS record
    /// * `name` - Host name
    /// * `address` - Record value
    /// * `ttl` - Time to live in seconds
    ///
    /// # Returns
    ///
    /// A new DnsRecord instance
    pub fn new(record_type: RecordType, name: String, address: String, ttl: u32) -> Self {
        Self {
            record_type,
            name,
            address,
            mx_pref: None,
            ttl,
        }
    }

    /// Set MX priority for MX records
    pub fn with_mx_priority(mut self, priority: u32) -> Self {
        self.mx_pref = Some(priority);
        self
    }
}
