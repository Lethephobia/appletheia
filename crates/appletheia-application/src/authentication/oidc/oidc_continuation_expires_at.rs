use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::OidcLoginAttemptExpiresAt;

/// Represents when an OIDC continuation expires.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OidcContinuationExpiresAt(Timestamp);

impl OidcContinuationExpiresAt {
    /// Returns the wrapped timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl From<Timestamp> for OidcContinuationExpiresAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OidcContinuationExpiresAt> for Timestamp {
    fn from(value: OidcContinuationExpiresAt) -> Self {
        value.0
    }
}

impl From<OidcLoginAttemptExpiresAt> for OidcContinuationExpiresAt {
    fn from(value: OidcLoginAttemptExpiresAt) -> Self {
        Self(value.value())
    }
}

impl Display for OidcContinuationExpiresAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}
