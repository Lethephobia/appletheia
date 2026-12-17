use chrono::Duration;
use serde::{Deserialize, Serialize};

use super::AuthTokenExpiresInError;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(try_from = "Duration")]
pub struct AuthTokenExpiresIn(Duration);

impl AuthTokenExpiresIn {
    pub fn new(value: Duration) -> Result<Self, AuthTokenExpiresInError> {
        if value <= Duration::zero() {
            return Err(AuthTokenExpiresInError::NonPositive);
        }

        Ok(Self(value))
    }

    pub fn value(&self) -> Duration {
        self.0
    }
}

impl TryFrom<Duration> for AuthTokenExpiresIn {
    type Error = AuthTokenExpiresInError;

    fn try_from(value: Duration) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}
