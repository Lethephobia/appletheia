use jiff::SignedDuration;

use super::AuthTokenExchangeCodeExpiresInError;

/// Defines how long an auth token exchange code remains valid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuthTokenExchangeCodeExpiresIn(SignedDuration);

impl AuthTokenExchangeCodeExpiresIn {
    /// Creates a positive exchange code lifetime.
    pub fn new(value: SignedDuration) -> Result<Self, AuthTokenExchangeCodeExpiresInError> {
        if value <= SignedDuration::ZERO {
            return Err(AuthTokenExchangeCodeExpiresInError::NonPositive);
        }
        Ok(Self(value))
    }

    /// Returns the wrapped duration.
    pub fn value(&self) -> SignedDuration {
        self.0
    }
}
