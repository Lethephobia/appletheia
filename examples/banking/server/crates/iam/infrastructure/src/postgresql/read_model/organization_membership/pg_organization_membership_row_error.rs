use thiserror::Error;

#[derive(Debug, Error)]
pub(super) enum PgOrganizationMembershipRowError {
    #[error("unknown organization membership status: {0}")]
    UnknownStatus(String),
}
