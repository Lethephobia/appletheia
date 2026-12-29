use jiff::SignedDuration;

use super::{OutboxAttemptCount, OutboxRetryBackoffMultiplier};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct OutboxRetryDelay(SignedDuration);

impl OutboxRetryDelay {
    pub fn new(value: SignedDuration) -> Self {
        Self(value)
    }

    pub fn value(self) -> SignedDuration {
        self.0
    }

    pub fn for_attempt(
        self,
        attempt_count: OutboxAttemptCount,
        multiplier: OutboxRetryBackoffMultiplier,
        max: Self,
    ) -> Self {
        let base = self
            .0
            .max(SignedDuration::ZERO)
            .min(max.0.max(SignedDuration::ZERO));
        if base == SignedDuration::ZERO {
            return Self(base);
        }
        let exponent = attempt_count.value().saturating_sub(1).max(0) as f64;
        let seconds = base.as_secs_f64() * multiplier.value().powf(exponent);
        if seconds >= max.0.as_secs_f64() {
            return max;
        }
        Self(
            SignedDuration::try_from_secs_f64(seconds)
                .unwrap_or(max.0)
                .max(base)
                .min(max.0),
        )
    }
}

impl From<SignedDuration> for OutboxRetryDelay {
    fn from(value: SignedDuration) -> Self {
        Self::new(value)
    }
}

impl From<OutboxRetryDelay> for SignedDuration {
    fn from(value: OutboxRetryDelay) -> Self {
        value.value()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_from_first_failure_and_caps_at_maximum() {
        let base = OutboxRetryDelay::new(SignedDuration::from_millis(100));
        let max = OutboxRetryDelay::new(SignedDuration::from_millis(500));
        let multiplier = OutboxRetryBackoffMultiplier::default();
        for (attempt, milliseconds) in [(1, 100), (2, 200), (3, 400), (4, 500), (100, 500)] {
            assert_eq!(
                base.for_attempt(attempt.try_into().unwrap(), multiplier, max)
                    .value(),
                SignedDuration::from_millis(milliseconds)
            );
        }
        let restored_attempt = OutboxAttemptCount::try_from(3).unwrap();
        assert_eq!(
            base.for_attempt(restored_attempt, multiplier, max).value(),
            SignedDuration::from_millis(400)
        );
    }

    #[test]
    fn handles_constant_zero_and_extreme_backoff() {
        let base = OutboxRetryDelay::new(SignedDuration::from_secs(1));
        let max = OutboxRetryDelay::new(SignedDuration::from_secs(5));
        let attempt = OutboxAttemptCount::try_from(i64::MAX).unwrap();
        assert_eq!(
            base.for_attempt(attempt, 1.0.try_into().unwrap(), max),
            base
        );
        assert_eq!(
            base.for_attempt(attempt, f64::MAX.try_into().unwrap(), max),
            max
        );
        assert_eq!(
            max.for_attempt(1.try_into().unwrap(), Default::default(), base),
            base
        );
        let zero = OutboxRetryDelay::new(SignedDuration::ZERO);
        assert_eq!(
            zero.for_attempt(attempt, f64::MAX.try_into().unwrap(), max),
            zero
        );
        for invalid in [f64::NAN, f64::INFINITY, 0.5] {
            assert!(OutboxRetryBackoffMultiplier::try_from(invalid).is_err());
        }
    }
}
