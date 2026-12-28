use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::OrganizationReadModelReaderError;

#[derive(Debug, Error)]
pub enum OrganizationPublicQueryHandlerError {
    #[error("organization was not found")]
    NotFound,

    #[error(transparent)]
    OrganizationReadModelReader(#[from] OrganizationReadModelReaderError),
}

impl Retryability for OrganizationPublicQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::NotFound => false,
            Self::OrganizationReadModelReader(error) => error.is_retryable(),
        }
    }
}
