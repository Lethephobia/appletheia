use serde::{Deserialize, Serialize};

/// Describes why a deposit failed.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepositFailureReason {
    AccountDepositRejected,
}
