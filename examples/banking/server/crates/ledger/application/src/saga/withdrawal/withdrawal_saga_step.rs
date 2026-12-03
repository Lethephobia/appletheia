use appletheia::saga_step;

/// Lists the logical command-dispatch steps in a withdrawal saga.
#[saga_step]
#[serde(rename_all = "snake_case")]
pub enum WithdrawalSagaStep {
    ReserveFunds,
    ExecuteSettlement,
    ReleaseFunds,
    CommitFunds,
    Succeed,
    Fail,
}
