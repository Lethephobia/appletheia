use jiff::SignedDuration;

use super::OidcMaxAgeError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OidcMaxAge(SignedDuration);

impl OidcMaxAge {
    pub fn new(value: SignedDuration) -> Result<Self, OidcMaxAgeError> {
        if value < SignedDuration::ZERO {
            return Err(OidcMaxAgeError::Negative);
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> SignedDuration {
        self.0
    }
}
