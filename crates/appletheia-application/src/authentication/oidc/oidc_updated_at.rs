use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Represents the OIDC `updated_at` standard claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OidcUpdatedAt(Timestamp);

impl OidcUpdatedAt {
    /// Creates an OIDC updated-at claim value.
    pub fn new(value: Timestamp) -> Self {
        Self(value)
    }

    /// Returns the claim value.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}
