use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganizationJoinRequestProjectionStoreError {
    #[error("organization join request projection persistence failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("projected organization join request was not found")]
    NotFound,
}
