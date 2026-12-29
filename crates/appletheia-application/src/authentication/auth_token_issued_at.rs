use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::AuthTokenIssuedAtError;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
pub struct AuthTokenIssuedAt(Timestamp);

impl AuthTokenIssuedAt {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }

    pub fn try_to_unix_timestamp_seconds(&self) -> Result<u64, AuthTokenIssuedAtError> {
        if self.0 < Timestamp::UNIX_EPOCH {
            return Err(AuthTokenIssuedAtError::BeforeUnixEpoch);
        }
        Ok(self.0.as_second() as u64)
    }

    pub fn from_unix_timestamp_seconds(seconds: u64) -> Result<Self, AuthTokenIssuedAtError> {
        let seconds_i64 = i64::try_from(seconds)
            .map_err(|_| AuthTokenIssuedAtError::InvalidUnixTimestampSeconds { seconds })?;
        let value = Timestamp::from_second(seconds_i64)
            .map_err(|_| AuthTokenIssuedAtError::InvalidUnixTimestampSeconds { seconds })?;
        Ok(Self(value))
    }
}

impl Default for AuthTokenIssuedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for AuthTokenIssuedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<AuthTokenIssuedAt> for Timestamp {
    fn from(value: AuthTokenIssuedAt) -> Self {
        value.0
    }
}

impl Display for AuthTokenIssuedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::AuthTokenIssuedAt;
    use crate::authentication::AuthTokenIssuedAtError;

    #[test]
    fn try_to_unix_timestamp_seconds_returns_seconds_since_epoch() {
        let issued_at = AuthTokenIssuedAt::from(
            "2026-03-13T12:00:00Z"
                .parse::<Timestamp>()
                .expect("valid timestamp"),
        );

        let seconds = issued_at
            .try_to_unix_timestamp_seconds()
            .expect("timestamp should be valid");

        assert_eq!(seconds, 1_773_403_200);
    }

    #[test]
    fn try_to_unix_timestamp_seconds_rejects_timestamps_before_epoch() {
        let issued_at = AuthTokenIssuedAt::from(
            "1969-12-31T23:59:59.999999999Z"
                .parse::<Timestamp>()
                .expect("valid timestamp"),
        );

        let error = issued_at
            .try_to_unix_timestamp_seconds()
            .expect_err("timestamp should be rejected");

        assert_eq!(error, AuthTokenIssuedAtError::BeforeUnixEpoch);
    }

    #[test]
    fn from_unix_timestamp_seconds_restores_timestamp() {
        let issued_at = AuthTokenIssuedAt::from_unix_timestamp_seconds(1_773_403_200)
            .expect("timestamp should be valid");

        assert_eq!(
            issued_at.value(),
            "2026-03-13T12:00:00Z"
                .parse::<Timestamp>()
                .expect("valid timestamp")
        );
    }

    #[test]
    fn from_unix_timestamp_seconds_rejects_out_of_range_values() {
        let seconds = u64::MAX;

        let error = AuthTokenIssuedAt::from_unix_timestamp_seconds(seconds)
            .expect_err("timestamp should be rejected");

        assert_eq!(
            error,
            AuthTokenIssuedAtError::InvalidUnixTimestampSeconds { seconds }
        );
    }
}
