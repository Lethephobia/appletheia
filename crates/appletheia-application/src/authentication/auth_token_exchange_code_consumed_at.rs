use std::{fmt, fmt::Display};

use jiff::Timestamp;

/// Represents when an auth token exchange code record was consumed.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct AuthTokenExchangeCodeConsumedAt(Timestamp);

impl AuthTokenExchangeCodeConsumedAt {
    /// Returns the current timestamp.
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// Returns the wrapped timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for AuthTokenExchangeCodeConsumedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for AuthTokenExchangeCodeConsumedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<AuthTokenExchangeCodeConsumedAt> for Timestamp {
    fn from(value: AuthTokenExchangeCodeConsumedAt) -> Self {
        value.0
    }
}

impl Display for AuthTokenExchangeCodeConsumedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}
