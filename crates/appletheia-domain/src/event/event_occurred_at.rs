use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Represents the timestamp at which an event occurred.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EventOccurredAt(Timestamp);

impl EventOccurredAt {
    /// Creates a timestamp using the current UTC time.
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// Returns the underlying UTC timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for EventOccurredAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for EventOccurredAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<EventOccurredAt> for Timestamp {
    fn from(value: EventOccurredAt) -> Self {
        value.0
    }
}

impl Display for EventOccurredAt {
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
        let occurred_at = EventOccurredAt::now();
        let after = Timestamp::now();

        let occurred_at = occurred_at.value();
        assert!(
            occurred_at >= before,
            "expected {occurred_at} to be after {before}"
        );
        assert!(
            occurred_at <= after,
            "expected {occurred_at} to be before {after}"
        );
    }

    #[test]
    fn value_returns_inner_timestamp() {
        let timestamp = "2024-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
        let occurred_at = EventOccurredAt::from(timestamp);

        assert_eq!(occurred_at.value(), timestamp);
    }

    #[test]
    fn conversions_round_trip() {
        let timestamp = "2022-06-07T08:09:10Z".parse::<Timestamp>().unwrap();
        let occurred_at: EventOccurredAt = timestamp.into();
        let back_into_timestamp: Timestamp = occurred_at.into();

        assert_eq!(back_into_timestamp, timestamp);
    }

    #[test]
    fn display_matches_inner_timestamp() {
        let timestamp = "2030-12-31T23:59:59Z".parse::<Timestamp>().unwrap();
        let occurred_at = EventOccurredAt::from(timestamp);

        assert_eq!(occurred_at.to_string(), timestamp.to_string());
    }

    #[test]
    fn round_trips_utc_timestamps_and_normalizes_offsets() {
        let json = r#""2026-01-02T03:04:05.123456789Z""#;
        let occurred_at: EventOccurredAt = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_string(&occurred_at).unwrap(), json);
        let offset_json = r#""2026-01-02T12:04:05.123456789+09:00""#;
        assert_eq!(
            serde_json::from_str::<EventOccurredAt>(offset_json).unwrap(),
            occurred_at
        );
    }
}
