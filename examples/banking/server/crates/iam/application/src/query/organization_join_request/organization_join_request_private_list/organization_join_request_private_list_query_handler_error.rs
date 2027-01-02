use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::{
    OrganizationJoinRequestReadModelReaderError, OrganizationReadModelReaderError,
    UserReadModelReaderError,
};

#[derive(Debug, Error)]
pub enum OrganizationJoinRequestPrivateListQueryHandlerError {
    #[error(transparent)]
    OrganizationJoinRequestReadModelReader(#[from] OrganizationJoinRequestReadModelReaderError),

    #[error(transparent)]
    OrganizationReadModelReader(#[from] OrganizationReadModelReaderError),

    #[error(transparent)]
    UserReadModelReader(#[from] UserReadModelReaderError),
}

impl Retryability for OrganizationJoinRequestPrivateListQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::OrganizationJoinRequestReadModelReader(error) => error.is_retryable(),
            Self::OrganizationReadModelReader(error) => error.is_retryable(),
            Self::UserReadModelReader(error) => error.is_retryable(),
        }
    }
}
