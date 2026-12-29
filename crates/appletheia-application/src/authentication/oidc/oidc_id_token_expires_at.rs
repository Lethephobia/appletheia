use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OidcIdTokenExpiresAt(Timestamp);

impl OidcIdTokenExpiresAt {
    pub fn new(value: Timestamp) -> Self {
        Self(value)
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }
}
