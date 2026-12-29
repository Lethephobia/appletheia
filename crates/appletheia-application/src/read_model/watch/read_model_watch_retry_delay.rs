use std::time::Duration as StdDuration;

use jiff::SignedDuration;

use super::{ReadModelWatchRetryBackoffMultiplier, ReadModelWatchRetryDelayError};

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReadModelWatchRetryDelay(SignedDuration);

impl ReadModelWatchRetryDelay {
    pub fn default_max() -> Self {
        Self(SignedDuration::from_secs(5))
    }

    pub fn new(value: SignedDuration) -> Result<Self, ReadModelWatchRetryDelayError> {
        if value <= SignedDuration::ZERO {
            return Err(ReadModelWatchRetryDelayError::NonPositive);
        }
        Ok(Self(value))
    }

    pub fn value(self) -> SignedDuration {
        self.0
    }

    pub fn to_std(self) -> StdDuration {
        self.0.unsigned_abs()
    }

    pub fn next(self, multiplier: ReadModelWatchRetryBackoffMultiplier, max: Self) -> Self {
        let seconds = self.0.as_secs_f64() * multiplier.value();
        if seconds >= max.0.as_secs_f64() {
            return max;
        }
        Self(SignedDuration::try_from_secs_f64(seconds).unwrap_or(max.0))
            .max(self)
            .min(max)
    }
}

impl TryFrom<SignedDuration> for ReadModelWatchRetryDelay {
    type Error = ReadModelWatchRetryDelayError;

    fn try_from(value: SignedDuration) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl Default for ReadModelWatchRetryDelay {
    fn default() -> Self {
        Self(SignedDuration::from_millis(100))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_positive_delays_and_caps_backoff() {
        assert!(ReadModelWatchRetryDelay::new(SignedDuration::ZERO).is_err());
        assert!(ReadModelWatchRetryDelay::new(SignedDuration::from_nanos(-1)).is_err());
        let multiplier = ReadModelWatchRetryBackoffMultiplier::default();
        let max = ReadModelWatchRetryDelay::new(SignedDuration::from_millis(250)).unwrap();
        let delay = ReadModelWatchRetryDelay::default();
        let next = delay.next(multiplier, max);
        assert_eq!(next.value(), SignedDuration::from_millis(200));
        assert_eq!(next.next(multiplier, max), max);
        assert_eq!(max.next(multiplier, max), max);
        assert_eq!(delay.next(f64::MAX.try_into().unwrap(), max), max);
        let tiny = ReadModelWatchRetryDelay::new(SignedDuration::from_nanos(1)).unwrap();
        assert_eq!(tiny.next(1.0.try_into().unwrap(), max), tiny);
        for value in [f64::NAN, f64::INFINITY, 0.5] {
            assert!(ReadModelWatchRetryBackoffMultiplier::try_from(value).is_err());
        }
    }
}
