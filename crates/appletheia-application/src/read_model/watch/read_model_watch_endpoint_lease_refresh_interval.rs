use std::time::Duration as StdDuration;

use jiff::SignedDuration;

use super::ReadModelWatchEndpointLeaseRefreshIntervalError;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReadModelWatchEndpointLeaseRefreshInterval(SignedDuration);

impl ReadModelWatchEndpointLeaseRefreshInterval {
    pub fn new(
        value: SignedDuration,
    ) -> Result<Self, ReadModelWatchEndpointLeaseRefreshIntervalError> {
        if value <= SignedDuration::ZERO {
            return Err(ReadModelWatchEndpointLeaseRefreshIntervalError::NonPositive);
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> SignedDuration {
        self.0
    }

    pub fn to_std(&self) -> StdDuration {
        self.0.unsigned_abs()
    }
}

impl Default for ReadModelWatchEndpointLeaseRefreshInterval {
    fn default() -> Self {
        Self(SignedDuration::from_secs(20))
    }
}

impl TryFrom<SignedDuration> for ReadModelWatchEndpointLeaseRefreshInterval {
    type Error = ReadModelWatchEndpointLeaseRefreshIntervalError;

    fn try_from(value: SignedDuration) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<ReadModelWatchEndpointLeaseRefreshInterval> for SignedDuration {
    fn from(value: ReadModelWatchEndpointLeaseRefreshInterval) -> Self {
        value.value()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_positive_values_and_accepts_positive_values() {
        assert!(matches!(
            ReadModelWatchEndpointLeaseRefreshInterval::new(SignedDuration::ZERO),
            Err(ReadModelWatchEndpointLeaseRefreshIntervalError::NonPositive)
        ));
        assert!(
            ReadModelWatchEndpointLeaseRefreshInterval::try_from(SignedDuration::from_nanos(-1))
                .is_err()
        );
        assert_eq!(
            ReadModelWatchEndpointLeaseRefreshInterval::try_from(SignedDuration::from_nanos(1))
                .unwrap()
                .value(),
            SignedDuration::from_nanos(1)
        );
    }

    #[test]
    fn std_conversion_preserves_subseconds_and_large_durations() {
        for duration in [
            SignedDuration::from_nanos(1),
            SignedDuration::from_millis(1501),
            SignedDuration::MAX,
        ] {
            let interval = ReadModelWatchEndpointLeaseRefreshInterval::new(duration).unwrap();
            assert_eq!(interval.to_std(), StdDuration::try_from(duration).unwrap());
        }
    }
}
