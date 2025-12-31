/// Contact information types
pub mod contact;
/// DNS record types
pub mod dns_record;
/// Domain information types
pub mod domain;
/// Registration result types
pub mod registration_result;

pub use contact::Contact;
pub use dns_record::{DnsRecord, RecordType};
pub use domain::Domain;
pub use registration_result::RegistrationResult;
