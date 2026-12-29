use jiff::SignedDuration;
use serde::{Deserialize, Serialize};

use super::ObjectUploadExpiresInError;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(try_from = "(i64, i32)", into = "(i64, i32)")]
pub struct ObjectUploadExpiresIn(SignedDuration);

impl ObjectUploadExpiresIn {
    pub fn new(value: SignedDuration) -> Result<Self, ObjectUploadExpiresInError> {
        if value <= SignedDuration::ZERO {
            return Err(ObjectUploadExpiresInError::NonPositive);
        }

        Ok(Self(value))
    }

    pub fn value(&self) -> SignedDuration {
        self.0
    }
}

impl TryFrom<SignedDuration> for ObjectUploadExpiresIn {
    type Error = ObjectUploadExpiresInError;

    fn try_from(value: SignedDuration) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<(i64, i32)> for ObjectUploadExpiresIn {
    type Error = ObjectUploadExpiresInError;

    fn try_from((seconds, nanos): (i64, i32)) -> Result<Self, Self::Error> {
        if !(0..1_000_000_000).contains(&nanos) {
            return Err(ObjectUploadExpiresInError::InvalidNanoseconds);
        }
        Self::new(SignedDuration::new(seconds, nanos))
    }
}

impl From<ObjectUploadExpiresIn> for (i64, i32) {
    fn from(value: ObjectUploadExpiresIn) -> Self {
        (value.0.as_secs(), value.0.subsec_nanos())
    }
}

#[cfg(test)]
mod tests {
    use jiff::SignedDuration;

    use super::*;

    #[test]
    fn new_rejects_non_positive_duration() {
        let error = ObjectUploadExpiresIn::new(SignedDuration::ZERO)
            .expect_err("zero duration should be rejected");

        assert!(matches!(error, ObjectUploadExpiresInError::NonPositive));
    }

    #[test]
    fn preserves_seconds_and_nanoseconds_and_rejects_invalid_durations() {
        let json = "[12,345000000]";
        let duration: ObjectUploadExpiresIn = serde_json::from_str(json).unwrap();
        assert_eq!(duration.value(), SignedDuration::from_millis(12_345));
        assert_eq!(serde_json::to_string(&duration).unwrap(), json);

        for invalid in ["[0,0]", "[-1,0]", "[1,-1]", "[0,1000000000]"] {
            assert!(serde_json::from_str::<ObjectUploadExpiresIn>(invalid).is_err());
        }
    }
}
