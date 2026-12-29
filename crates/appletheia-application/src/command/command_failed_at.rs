use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Represents the timestamp at which a command became terminally failed.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CommandFailedAt(Timestamp);

impl CommandFailedAt {
    /// Creates a command failure timestamp using the current UTC time.
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// Returns the underlying UTC timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for CommandFailedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for CommandFailedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<CommandFailedAt> for Timestamp {
    fn from(value: CommandFailedAt) -> Self {
        value.value()
    }
}

impl Display for CommandFailedAt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn now_produces_timestamp_close_to_current_time() {
        let before = Timestamp::now();
        let failed_at = CommandFailedAt::now();
        let after = Timestamp::now();

        assert!(failed_at.value() >= before);
        assert!(failed_at.value() <= after);
    }

    #[test]
    fn conversions_round_trip() {
        let timestamp = "2026-09-05T01:02:03Z".parse::<Timestamp>().unwrap();
        let failed_at = CommandFailedAt::from(timestamp);
        let restored: Timestamp = failed_at.into();

        assert_eq!(restored, timestamp);
    }

    #[test]
    fn display_formats_underlying_timestamp() {
        let timestamp = "2026-09-05T01:02:03Z".parse::<Timestamp>().unwrap();
        let failed_at = CommandFailedAt::from(timestamp);

        assert_eq!(failed_at.to_string(), timestamp.to_string());
    }
}
