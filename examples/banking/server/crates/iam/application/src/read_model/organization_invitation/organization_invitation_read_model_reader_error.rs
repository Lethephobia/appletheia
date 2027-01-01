use appletheia::application::Retryability;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganizationInvitationReadModelReaderError {
    #[error("organization invitation read failed")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("invalid organization invitation read model")]
    InvalidData(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl Retryability for OrganizationInvitationReadModelReaderError {
    fn is_retryable(&self) -> bool {
        matches!(self, Self::Persistence(_))
    }
}
