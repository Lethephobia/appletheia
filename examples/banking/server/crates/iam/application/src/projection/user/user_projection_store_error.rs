use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserProjectionStoreError {
    #[error("user projection persistence failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("projected user was not found")]
    NotFound,
}
