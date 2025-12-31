use serde::{Deserialize, Serialize};

/// Domain information from the Namecheap API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Domain {
    /// Domain ID
    pub id: String,
    /// Domain name
    pub name: String,
    /// User who owns the domain
    pub user: String,
    /// Creation date
    pub created: String,
    /// Expiration date
    pub expires: String,
    /// Whether the domain is locked
    pub is_locked: bool,
    /// Whether auto-renew is enabled
    pub auto_renew: bool,
    /// Whether WHOIS guard is enabled
    pub whois_guard: bool,
    /// Whether the domain is premium
    pub is_premium: bool,
}

impl Domain {
    /// Parse domain from XML attributes
    ///
    /// # Arguments
    ///
    /// * `id` - Domain ID
    /// * `name` - Domain name
    /// * `user` - Domain owner username
    /// * `created` - Creation date string
    /// * `expires` - Expiration date string
    /// * `is_locked` - Lock status
    /// * `auto_renew` - Auto-renew status
    /// * `whois_guard` - WHOIS guard status
    /// * `is_premium` - Premium domain status
    ///
    /// # Returns
    ///
    /// A new Domain instance
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        name: String,
        user: String,
        created: String,
        expires: String,
        is_locked: bool,
        auto_renew: bool,
        whois_guard: bool,
        is_premium: bool,
    ) -> Self {
        Self {
            id,
            name,
            user,
            created,
            expires,
            is_locked,
            auto_renew,
            whois_guard,
            is_premium,
        }
    }
}
