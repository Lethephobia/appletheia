use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReadModelChangedAt(Timestamp);

impl ReadModelChangedAt {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for ReadModelChangedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for ReadModelChangedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<ReadModelChangedAt> for Timestamp {
    fn from(value: ReadModelChangedAt) -> Self {
        value.value()
    }
}

impl Display for ReadModelChangedAt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.value())
    }
}
