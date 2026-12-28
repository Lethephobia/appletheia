use appletheia::application::Retryability;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganizationReadModelReaderError {
    #[error("multiple projected organizations have the same handle")]
    AmbiguousHandle,

    #[error("organization read failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("invalid organization read model")]
    InvalidData(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl Retryability for OrganizationReadModelReaderError {
    fn is_retryable(&self) -> bool {
        matches!(self, Self::AmbiguousHandle | Self::Persistence(_))
    }
}
