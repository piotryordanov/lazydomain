use thiserror::Error;

/// Errors that can occur when using the Namecheap API client
#[derive(Error, Debug)]
pub enum Error {
    /// HTTP request failed
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),

    /// XML parsing failed
    #[error("XML parsing failed: {0}")]
    XmlError(#[from] quick_xml::DeError),

    /// API returned an error response
    #[error("API error: {0}")]
    ApiError(String),

    /// Invalid API response format
    #[error("Invalid response format: {0}")]
    InvalidResponse(String),

    /// Missing required field in response
    #[error("Missing required field: {0}")]
    MissingField(String),

    /// Authentication failed
    #[error("Authentication failed: {0}")]
    AuthenticationError(String),

    /// Invalid configuration
    #[error("Invalid configuration: {0}")]
    ConfigError(String),
}

/// Result type alias for Namecheap API operations
pub type Result<T> = std::result::Result<T, Error>;
