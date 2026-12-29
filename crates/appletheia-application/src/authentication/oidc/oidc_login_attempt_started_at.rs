use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Represents when an OIDC login attempt started.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OidcLoginAttemptStartedAt(Timestamp);

impl OidcLoginAttemptStartedAt {
    /// Returns the current timestamp.
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// Returns the wrapped timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for OidcLoginAttemptStartedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for OidcLoginAttemptStartedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OidcLoginAttemptStartedAt> for Timestamp {
    fn from(value: OidcLoginAttemptStartedAt) -> Self {
        value.0
    }
}

impl Display for OidcLoginAttemptStartedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}
