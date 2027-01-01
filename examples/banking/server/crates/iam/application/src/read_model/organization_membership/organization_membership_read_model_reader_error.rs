use appletheia::application::Retryability;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganizationMembershipReadModelReaderError {
    #[error("organization membership read failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("invalid organization membership read model")]
    InvalidData(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl Retryability for OrganizationMembershipReadModelReaderError {
    fn is_retryable(&self) -> bool {
        matches!(self, Self::Persistence(_))
    }
}
