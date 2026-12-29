use std::{fmt, fmt::Display};

use jiff::Timestamp;

use super::OutboxLeaseDuration;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct OutboxLeaseExpiresAt(Timestamp);

impl OutboxLeaseExpiresAt {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }

    pub fn from_now(expires_in: OutboxLeaseDuration) -> Self {
        Self(Timestamp::now() + expires_in.value())
    }
}

impl Default for OutboxLeaseExpiresAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for OutboxLeaseExpiresAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OutboxLeaseExpiresAt> for Timestamp {
    fn from(value: OutboxLeaseExpiresAt) -> Self {
        value.0
    }
}

impl Display for OutboxLeaseExpiresAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::SignedDuration;

    #[test]
    fn default_uses_now() {
        let before = Timestamp::now();
        let lease_expires_at = OutboxLeaseExpiresAt::default();
        let after = Timestamp::now();

        let value = lease_expires_at.value();
        assert!(value >= before, "expected {value} to be after {before}");
        assert!(value <= after, "expected {value} to be before {after}");
    }

    #[test]
    fn value_returns_inner_timestamp() {
        let timestamp = "2024-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
        let lease_expires_at = OutboxLeaseExpiresAt::from(timestamp);

        assert_eq!(lease_expires_at.value(), timestamp);
    }

    #[test]
    fn conversions_round_trip() {
        let timestamp = "2022-06-07T08:09:10Z".parse::<Timestamp>().unwrap();
        let wrapped: OutboxLeaseExpiresAt = timestamp.into();
        let back: Timestamp = wrapped.into();

        assert_eq!(back, timestamp);
    }

    #[test]
    fn display_matches_inner_timestamp() {
        let timestamp = "2030-12-31T23:59:59Z".parse::<Timestamp>().unwrap();
        let lease_expires_at = OutboxLeaseExpiresAt::from(timestamp);

        assert_eq!(lease_expires_at.to_string(), timestamp.to_string());
    }

    #[test]
    fn from_now_adds_duration_to_now() {
        let backoff = OutboxLeaseDuration::from(SignedDuration::from_secs(30));
        let before = Timestamp::now();
        let lease_expires_at = OutboxLeaseExpiresAt::from_now(backoff);
        let after = Timestamp::now();

        let value = lease_expires_at.value();
        let duration = backoff.value();
        let min_expected = before + duration;
        let max_expected = after + duration;

        assert!(
            value >= min_expected,
            "expected {value} to be after {min_expected}"
        );
        assert!(
            value <= max_expected,
            "expected {value} to be before {max_expected}"
        );
    }
}
