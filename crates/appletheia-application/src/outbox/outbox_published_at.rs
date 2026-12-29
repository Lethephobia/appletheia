use std::{fmt, fmt::Display};

use jiff::Timestamp;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct OutboxPublishedAt(Timestamp);

impl OutboxPublishedAt {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for OutboxPublishedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for OutboxPublishedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OutboxPublishedAt> for Timestamp {
    fn from(value: OutboxPublishedAt) -> Self {
        value.0
    }
}

impl Display for OutboxPublishedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_produces_timestamp_close_to_now() {
        let before = Timestamp::now();
        let published_at = OutboxPublishedAt::now();
        let after = Timestamp::now();

        let published_at = published_at.value();
        assert!(
            published_at >= before,
            "expected {published_at} to be after {before}"
        );
        assert!(
            published_at <= after,
            "expected {published_at} to be before {after}"
        );
    }

    #[test]
    fn value_returns_inner_timestamp() {
        let timestamp = "2024-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
        let published_at = OutboxPublishedAt::from(timestamp);

        assert_eq!(published_at.value(), timestamp);
    }

    #[test]
    fn conversions_round_trip() {
        let timestamp = "2022-06-07T08:09:10Z".parse::<Timestamp>().unwrap();
        let published_at: OutboxPublishedAt = timestamp.into();
        let back_into_timestamp: Timestamp = published_at.into();

        assert_eq!(back_into_timestamp, timestamp);
    }

    #[test]
    fn display_matches_inner_timestamp() {
        let timestamp = "2030-12-31T23:59:59Z".parse::<Timestamp>().unwrap();
        let published_at = OutboxPublishedAt::from(timestamp);

        assert_eq!(published_at.to_string(), timestamp.to_string());
    }
}
