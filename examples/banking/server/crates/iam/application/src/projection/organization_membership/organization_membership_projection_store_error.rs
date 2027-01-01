use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganizationMembershipProjectionStoreError {
    #[error("organization membership projection persistence failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("projected organization membership was not found")]
    NotFound,
}
