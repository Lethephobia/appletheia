use std::{fmt, fmt::Display};

use jiff::Timestamp;

use super::AuthTokenExchangeCodeExpiresIn;

/// Represents when an auth token exchange code record expires.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct AuthTokenExchangeCodeExpiresAt(Timestamp);

impl AuthTokenExchangeCodeExpiresAt {
    /// Creates an expiration timestamp from the current time and the provided lifetime.
    pub fn from_now(expires_in: AuthTokenExchangeCodeExpiresIn) -> Self {
        Self(Timestamp::now() + expires_in.value())
    }

    /// Returns the wrapped timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl From<Timestamp> for AuthTokenExchangeCodeExpiresAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<AuthTokenExchangeCodeExpiresAt> for Timestamp {
    fn from(value: AuthTokenExchangeCodeExpiresAt) -> Self {
        value.0
    }
}

impl Display for AuthTokenExchangeCodeExpiresAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}
