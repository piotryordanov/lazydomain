//! Method to send HTTP requests to the API

use crate::client::NamecheapClient;
use crate::error::Result;

impl NamecheapClient {
    /// Send an API request and get the response
    ///
    /// # Arguments
    ///
    /// * `url` - The complete API URL
    ///
    /// # Returns
    ///
    /// The API response as a string
    ///
    /// # Errors
    ///
    /// Returns an error if the HTTP request fails
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// // This is an internal method used by the crate
    /// // See domains::list() or dns::get_hosts() for public API examples
    /// ```
    pub(crate) async fn send_request(&self, url: &str) -> Result<String> {
        let response = self.http_client.get(url).send().await?;
        let text = response.text().await?;
        Ok(text)
    }
}
