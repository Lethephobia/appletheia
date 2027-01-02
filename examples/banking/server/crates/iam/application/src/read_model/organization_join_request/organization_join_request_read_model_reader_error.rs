use appletheia::application::Retryability;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganizationJoinRequestReadModelReaderError {
    #[error("organization join request read failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("invalid organization join request read model")]
    InvalidData(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl Retryability for OrganizationJoinRequestReadModelReaderError {
    fn is_retryable(&self) -> bool {
        matches!(self, Self::Persistence(_))
    }
}
