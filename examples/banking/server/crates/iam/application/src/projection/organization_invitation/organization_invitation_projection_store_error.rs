use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganizationInvitationProjectionStoreError {
    #[error("organization invitation projection persistence failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("projected organization invitation was not found")]
    NotFound,
}
