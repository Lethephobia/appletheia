use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganizationProjectionStoreError {
    #[error("organization projection persistence failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("projected organization was not found")]
    NotFound,
}
