/// Contact information types
pub mod contact;
/// Domain information types
pub mod domain;
/// DNS record types
pub mod dns_record;
/// Registration result types
pub mod registration_result;

pub use contact::Contact;
pub use dns_record::{DnsRecord, RecordType};
pub use domain::Domain;
pub use registration_result::RegistrationResult;
