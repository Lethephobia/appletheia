use std::{fmt, fmt::Display};

use jiff::Timestamp;

/// Represents the timestamp at which a snapshot was materialized.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct SnapshotMaterializedAt(Timestamp);

impl SnapshotMaterializedAt {
    /// Creates a timestamp using the current UTC time.
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// Returns the underlying UTC timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for SnapshotMaterializedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for SnapshotMaterializedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<SnapshotMaterializedAt> for Timestamp {
    fn from(value: SnapshotMaterializedAt) -> Self {
        value.0
    }
}

impl Display for SnapshotMaterializedAt {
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
        let materialized_at = SnapshotMaterializedAt::now();
        let after = Timestamp::now();

        let materialized_at = materialized_at.value();
        assert!(
            materialized_at >= before,
            "expected {materialized_at} to be after {before}"
        );
        assert!(
            materialized_at <= after,
            "expected {materialized_at} to be before {after}"
        );
    }

    #[test]
    fn value_returns_inner_timestamp() {
        let timestamp = "2024-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
        let materialized_at = SnapshotMaterializedAt::from(timestamp);

        assert_eq!(materialized_at.value(), timestamp);
    }

    #[test]
    fn conversions_round_trip() {
        let timestamp = "2022-06-07T08:09:10Z".parse::<Timestamp>().unwrap();
        let materialized_at: SnapshotMaterializedAt = timestamp.into();
        let back_into_timestamp: Timestamp = materialized_at.into();

        assert_eq!(back_into_timestamp, timestamp);
    }

    #[test]
    fn display_matches_inner_timestamp() {
        let timestamp = "2030-12-31T23:59:59Z".parse::<Timestamp>().unwrap();
        let materialized_at = SnapshotMaterializedAt::from(timestamp);

        assert_eq!(materialized_at.to_string(), timestamp.to_string());
    }
}
