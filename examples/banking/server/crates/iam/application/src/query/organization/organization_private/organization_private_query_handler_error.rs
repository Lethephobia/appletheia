use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::{OrganizationReadModelReaderError, UserReadModelReaderError};

#[derive(Debug, Error)]
pub enum OrganizationPrivateQueryHandlerError {
    #[error("organization was not found")]
    NotFound,

    #[error(transparent)]
    OrganizationReadModelReader(#[from] OrganizationReadModelReaderError),

    #[error(transparent)]
    UserReadModelReader(#[from] UserReadModelReaderError),
}

impl Retryability for OrganizationPrivateQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::NotFound => false,
            Self::OrganizationReadModelReader(error) => error.is_retryable(),
            Self::UserReadModelReader(error) => error.is_retryable(),
        }
    }
}
