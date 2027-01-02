use thiserror::Error;

#[derive(Debug, Error)]
pub(super) enum PgOrganizationJoinRequestRowError {
    #[error("unknown organization join request status: {0}")]
    UnknownStatus(String),
}
