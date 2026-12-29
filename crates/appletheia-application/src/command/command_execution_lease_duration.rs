use jiff::SignedDuration;

/// Bounds how long one command execution attempt holds its lease.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct CommandExecutionLeaseDuration(SignedDuration);

impl CommandExecutionLeaseDuration {
    pub fn new(value: SignedDuration) -> Self {
        Self(value)
    }

    pub fn value(&self) -> SignedDuration {
        self.0
    }
}

impl Default for CommandExecutionLeaseDuration {
    fn default() -> Self {
        Self(SignedDuration::from_mins(5))
    }
}

impl From<SignedDuration> for CommandExecutionLeaseDuration {
    fn from(value: SignedDuration) -> Self {
        Self::new(value)
    }
}

impl From<CommandExecutionLeaseDuration> for SignedDuration {
    fn from(value: CommandExecutionLeaseDuration) -> Self {
        value.value()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_five_minutes() {
        assert_eq!(
            CommandExecutionLeaseDuration::default().value(),
            SignedDuration::from_mins(5)
        );
    }

    #[test]
    fn conversions_round_trip() {
        let duration = SignedDuration::from_secs(30);
        let wrapped = CommandExecutionLeaseDuration::from(duration);
        let restored = SignedDuration::from(wrapped);

        assert_eq!(restored, duration);
    }
}
