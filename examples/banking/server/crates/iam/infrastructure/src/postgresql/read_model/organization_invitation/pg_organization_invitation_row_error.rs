use thiserror::Error;

#[derive(Debug, Error)]
pub(super) enum PgOrganizationInvitationRowError {
    #[error("unknown organization invitation status: {0}")]
    UnknownStatus(String),
}
