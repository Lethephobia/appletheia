use std::{fmt, fmt::Display};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReadModelWatchNotifiedAt(Timestamp);

impl ReadModelWatchNotifiedAt {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }
}

impl Default for ReadModelWatchNotifiedAt {
    fn default() -> Self {
        Self::now()
    }
}

impl From<Timestamp> for ReadModelWatchNotifiedAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<ReadModelWatchNotifiedAt> for Timestamp {
    fn from(value: ReadModelWatchNotifiedAt) -> Self {
        value.value()
    }
}

impl Display for ReadModelWatchNotifiedAt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.value())
    }
}
