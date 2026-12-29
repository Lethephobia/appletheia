use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Represents the current UTC date and time used to evaluate domain rules.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CurrentDateTime(Timestamp);

impl CurrentDateTime {
    /// Creates a new current date-time value.
    pub fn new() -> Self {
        Self(Timestamp::now())
    }

    /// Returns the underlying UTC timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for CurrentDateTime {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Timestamp> for CurrentDateTime {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<CurrentDateTime> for Timestamp {
    fn from(value: CurrentDateTime) -> Self {
        value.0
    }
}

impl Display for CurrentDateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::CurrentDateTime;

    #[test]
    fn value_returns_inner_timestamp() {
        let timestamp = "2024-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
        let now = CurrentDateTime::from(timestamp);

        assert_eq!(now.value(), timestamp);
    }

    #[test]
    fn conversions_round_trip() {
        let timestamp = "2022-06-07T08:09:10Z".parse::<Timestamp>().unwrap();
        let now: CurrentDateTime = timestamp.into();
        let back_into_timestamp: Timestamp = now.into();

        assert_eq!(back_into_timestamp, timestamp);
    }

    #[test]
    fn new_uses_current_utc_timestamp() {
        let before = Timestamp::now();
        let now = CurrentDateTime::new();
        let after = Timestamp::now();

        assert!(before <= now.value());
        assert!(now.value() <= after);
    }

    #[test]
    fn display_matches_inner_timestamp() {
        let timestamp = "2030-12-31T23:59:59Z".parse::<Timestamp>().unwrap();
        let now = CurrentDateTime::from(timestamp);

        assert_eq!(now.to_string(), timestamp.to_string());
    }
}
