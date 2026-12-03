use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserIdentityProjectionStoreError {
    #[error("user identity projection persistence failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("projected user identity was not found")]
    NotFound,
}
