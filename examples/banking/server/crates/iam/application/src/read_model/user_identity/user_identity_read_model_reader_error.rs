use appletheia::application::Retryability;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserIdentityReadModelReaderError {
    #[error("user identity read failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("invalid user identity read model")]
    InvalidData(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl Retryability for UserIdentityReadModelReaderError {
    fn is_retryable(&self) -> bool {
        matches!(self, Self::Persistence(_))
    }
}
