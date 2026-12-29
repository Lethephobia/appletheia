use jiff::SignedDuration;

use super::ReadModelWatchEndpointLeaseDurationError;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReadModelWatchEndpointLeaseDuration(SignedDuration);

impl ReadModelWatchEndpointLeaseDuration {
    pub fn new(value: SignedDuration) -> Result<Self, ReadModelWatchEndpointLeaseDurationError> {
        if value <= SignedDuration::ZERO {
            return Err(ReadModelWatchEndpointLeaseDurationError::NonPositive);
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> SignedDuration {
        self.0
    }
}

impl Default for ReadModelWatchEndpointLeaseDuration {
    fn default() -> Self {
        Self(SignedDuration::from_secs(60))
    }
}

impl TryFrom<SignedDuration> for ReadModelWatchEndpointLeaseDuration {
    type Error = ReadModelWatchEndpointLeaseDurationError;

    fn try_from(value: SignedDuration) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<ReadModelWatchEndpointLeaseDuration> for SignedDuration {
    fn from(value: ReadModelWatchEndpointLeaseDuration) -> Self {
        value.value()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_positive_values_and_accepts_positive_values() {
        assert!(matches!(
            ReadModelWatchEndpointLeaseDuration::new(SignedDuration::ZERO),
            Err(ReadModelWatchEndpointLeaseDurationError::NonPositive)
        ));
        assert!(
            ReadModelWatchEndpointLeaseDuration::try_from(SignedDuration::from_nanos(-1)).is_err()
        );
        assert_eq!(
            ReadModelWatchEndpointLeaseDuration::try_from(SignedDuration::from_nanos(1))
                .unwrap()
                .value(),
            SignedDuration::from_nanos(1)
        );
    }
}
