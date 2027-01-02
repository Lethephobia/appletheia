use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::{
    OrganizationJoinRequestReadModelReaderError, OrganizationReadModelReaderError,
    UserReadModelReaderError,
};

#[derive(Debug, Error)]
pub enum OrganizationJoinRequestPrivateQueryHandlerError {
    #[error("organization join request was not found")]
    NotFound,

    #[error(transparent)]
    OrganizationJoinRequestReadModelReader(#[from] OrganizationJoinRequestReadModelReaderError),

    #[error(transparent)]
    OrganizationReadModelReader(#[from] OrganizationReadModelReaderError),

    #[error(transparent)]
    UserReadModelReader(#[from] UserReadModelReaderError),
}

impl Retryability for OrganizationJoinRequestPrivateQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::NotFound => false,
            Self::OrganizationJoinRequestReadModelReader(error) => error.is_retryable(),
            Self::OrganizationReadModelReader(error) => error.is_retryable(),
            Self::UserReadModelReader(error) => error.is_retryable(),
        }
    }
}
