use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Represents when an OIDC login attempt was consumed.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OidcLoginAttemptConsumedAt(Timestamp);

impl OidcLoginAttemptConsumedAt {
    /// Returns the current timestamp.
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// Returns the wrapped timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for OidcLoginAttemptConsumedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for OidcLoginAttemptConsumedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OidcLoginAttemptConsumedAt> for Timestamp {
    fn from(value: OidcLoginAttemptConsumedAt) -> Self {
        value.0
    }
}

impl Display for OidcLoginAttemptConsumedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}
