use std::{fmt, fmt::Display};

use jiff::Timestamp;

use super::ReadModelWatchEndpointLeaseDuration;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct ReadModelWatchEndpointLeaseExpiresAt(Timestamp);

impl ReadModelWatchEndpointLeaseExpiresAt {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    pub fn is_expired_at(&self, now: Timestamp) -> bool {
        self.0 <= now
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }

    pub fn from_now(lease_duration: ReadModelWatchEndpointLeaseDuration) -> Self {
        Self(Timestamp::now() + lease_duration.value())
    }
}

impl Default for ReadModelWatchEndpointLeaseExpiresAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for ReadModelWatchEndpointLeaseExpiresAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<ReadModelWatchEndpointLeaseExpiresAt> for Timestamp {
    fn from(value: ReadModelWatchEndpointLeaseExpiresAt) -> Self {
        value.0
    }
}

impl Display for ReadModelWatchEndpointLeaseExpiresAt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::SignedDuration;

    #[test]
    fn expires_at_the_deadline() {
        let now = Timestamp::now();
        let expires_at = ReadModelWatchEndpointLeaseExpiresAt::from(now);
        assert!(!expires_at.is_expired_at(now - SignedDuration::from_nanos(1)));
        assert!(expires_at.is_expired_at(now));
        assert!(expires_at.is_expired_at(now + SignedDuration::from_nanos(1)));
    }
}
