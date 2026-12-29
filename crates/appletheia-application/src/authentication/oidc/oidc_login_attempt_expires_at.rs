use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::{OidcLoginAttemptExpiresIn, OidcLoginAttemptStartedAt};

/// Represents when an OIDC login attempt expires.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OidcLoginAttemptExpiresAt(Timestamp);

impl OidcLoginAttemptExpiresAt {
    /// Creates an expiration timestamp from `started_at` and the provided lifetime.
    pub fn from_started_at(
        started_at: OidcLoginAttemptStartedAt,
        expires_in: OidcLoginAttemptExpiresIn,
    ) -> Self {
        Self(started_at.value() + expires_in.value())
    }

    /// Returns the wrapped timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl From<Timestamp> for OidcLoginAttemptExpiresAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OidcLoginAttemptExpiresAt> for Timestamp {
    fn from(value: OidcLoginAttemptExpiresAt) -> Self {
        value.0
    }
}

impl Display for OidcLoginAttemptExpiresAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}
