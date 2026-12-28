use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::OrganizationReadModelReaderError;

#[derive(Debug, Error)]
pub enum OrganizationPublicListQueryHandlerError {
    #[error(transparent)]
    OrganizationReadModelReader(#[from] OrganizationReadModelReaderError),
}

impl Retryability for OrganizationPublicListQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::OrganizationReadModelReader(error) => error.is_retryable(),
        }
    }
}
