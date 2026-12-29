use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Represents when an OIDC continuation was consumed.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OidcContinuationConsumedAt(Timestamp);

impl OidcContinuationConsumedAt {
    /// Returns the current timestamp.
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// Returns the wrapped timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for OidcContinuationConsumedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for OidcContinuationConsumedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OidcContinuationConsumedAt> for Timestamp {
    fn from(value: OidcContinuationConsumedAt) -> Self {
        value.0
    }
}

impl Display for OidcContinuationConsumedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}
