use appletheia::application::Retryability;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserReadModelReaderError {
    #[error("user read failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("invalid user read model")]
    InvalidData(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl Retryability for UserReadModelReaderError {
    fn is_retryable(&self) -> bool {
        matches!(self, Self::Persistence(_))
    }
}
