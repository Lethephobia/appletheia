use std::{fmt, fmt::Display};

use jiff::Timestamp;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct OutboxDeadLetteredAt(Timestamp);

impl OutboxDeadLetteredAt {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for OutboxDeadLetteredAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for OutboxDeadLetteredAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OutboxDeadLetteredAt> for Timestamp {
    fn from(value: OutboxDeadLetteredAt) -> Self {
        value.0
    }
}

impl Display for OutboxDeadLetteredAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}
