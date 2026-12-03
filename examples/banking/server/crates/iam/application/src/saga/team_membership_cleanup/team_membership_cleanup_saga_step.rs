use appletheia::saga_step;

#[saga_step]
#[serde(rename_all = "snake_case")]
pub enum TeamMembershipCleanupSagaStep {
    Start,
    ProcessPage,
    RecordMembershipSucceeded,
    RecordMembershipFailed,
}
