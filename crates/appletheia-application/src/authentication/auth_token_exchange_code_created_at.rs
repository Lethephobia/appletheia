use std::{fmt, fmt::Display};

use jiff::Timestamp;

/// Represents when an auth token exchange code record was created.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct AuthTokenExchangeCodeCreatedAt(Timestamp);

impl AuthTokenExchangeCodeCreatedAt {
    /// Returns the current timestamp.
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// Returns the wrapped timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for AuthTokenExchangeCodeCreatedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for AuthTokenExchangeCodeCreatedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<AuthTokenExchangeCodeCreatedAt> for Timestamp {
    fn from(value: AuthTokenExchangeCodeCreatedAt) -> Self {
        value.0
    }
}

impl Display for AuthTokenExchangeCodeCreatedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}
