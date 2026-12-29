use std::{fmt, fmt::Display};

use jiff::Timestamp;

use super::OutboxRetryDelay;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct OutboxNextAttemptAt(Timestamp);

impl OutboxNextAttemptAt {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }

    pub fn next(self, delay: OutboxRetryDelay) -> Self {
        Self(self.value() + delay.value())
    }
}

impl Default for OutboxNextAttemptAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for OutboxNextAttemptAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OutboxNextAttemptAt> for Timestamp {
    fn from(value: OutboxNextAttemptAt) -> Self {
        value.0
    }
}

impl Display for OutboxNextAttemptAt {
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
        let next_attempt = OutboxNextAttemptAt::default();
        let after = Timestamp::now();

        let value = next_attempt.value();
        assert!(value >= before, "expected {value} to be after {before}");
        assert!(value <= after, "expected {value} to be before {after}");
    }

    #[test]
    fn value_returns_inner_timestamp() {
        let t = Timestamp::now();
        let next_attempt = OutboxNextAttemptAt::from(t);
        assert_eq!(next_attempt.value(), t);
    }

    #[test]
    fn next_applies_delay_duration() {
        let base = Timestamp::now();
        let next_attempt = OutboxNextAttemptAt::from(base);
        let delay = OutboxRetryDelay::from(SignedDuration::from_secs(30));

        let advanced = next_attempt.next(delay);
        assert_eq!(advanced.value(), base + delay.value());
    }

    #[test]
    fn conversions_round_trip() {
        let t = Timestamp::now();
        let wrapped: OutboxNextAttemptAt = t.into();
        let back: Timestamp = wrapped.into();
        assert_eq!(back, t);
    }

    #[test]
    fn display_matches_inner_timestamp() {
        let t = Timestamp::now();
        let wrapped = OutboxNextAttemptAt::from(t);
        assert_eq!(wrapped.to_string(), t.to_string());
    }
}
