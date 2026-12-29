use jiff::SignedDuration;

use super::OidcTokenExpiresInError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OidcTokenExpiresIn(SignedDuration);

impl OidcTokenExpiresIn {
    pub fn new(value: SignedDuration) -> Result<Self, OidcTokenExpiresInError> {
        if value <= SignedDuration::ZERO {
            return Err(OidcTokenExpiresInError::NonPositive);
        }
        Ok(Self(value))
    }

    pub fn from_seconds(value: u64) -> Result<Self, OidcTokenExpiresInError> {
        let Ok(seconds) = i64::try_from(value) else {
            return Err(OidcTokenExpiresInError::TooLarge);
        };
        Self::new(SignedDuration::from_secs(seconds))
    }

    pub fn value(&self) -> SignedDuration {
        self.0
    }
}
