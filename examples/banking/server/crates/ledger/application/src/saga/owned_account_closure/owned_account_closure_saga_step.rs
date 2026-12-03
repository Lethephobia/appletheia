use appletheia::saga_step;

#[saga_step]
#[serde(rename_all = "snake_case")]
pub enum OwnedAccountClosureSagaStep {
    Start,
    ProcessPage,
    RecordAccountSucceeded,
    RecordAccountFailed,
}
