use appletheia::saga_step;

/// Lists the logical command-dispatch steps in a deposit saga.
#[saga_step]
#[serde(rename_all = "snake_case")]
pub enum DepositSagaStep {
    Deposit,
    Succeed,
    Fail,
}
