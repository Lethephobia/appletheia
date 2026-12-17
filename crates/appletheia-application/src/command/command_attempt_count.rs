use serde::{Deserialize, Deserializer, Serialize};

use super::CommandAttemptCountError;

/// Counts handler executions for one command message.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct CommandAttemptCount(u32);

impl CommandAttemptCount {
    pub const fn first() -> Self {
        Self(1)
    }

    pub const fn value(self) -> u32 {
        self.0
    }

    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl Default for CommandAttemptCount {
    fn default() -> Self {
        Self::first()
    }
}

impl<'de> Deserialize<'de> for CommandAttemptCount {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = u32::deserialize(deserializer)?;
        Self::try_from(i64::from(value)).map_err(serde::de::Error::custom)
    }
}

impl TryFrom<i64> for CommandAttemptCount {
    type Error = CommandAttemptCountError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        let converted = u32::try_from(value).map_err(|_| CommandAttemptCountError::OutOfRange)?;
        if converted == 0 {
            return Err(CommandAttemptCountError::Zero);
        }
        Ok(Self(converted))
    }
}

#[cfg(test)]
mod tests {
    use super::CommandAttemptCount;

    #[test]
    fn attempts_start_at_one() {
        let first = CommandAttemptCount::first();
        assert_eq!(CommandAttemptCount::default(), first);
        assert_eq!(
            serde_json::from_str::<CommandAttemptCount>("1").unwrap(),
            first
        );
        assert!(serde_json::from_str::<CommandAttemptCount>("0").is_err());
    }
}
