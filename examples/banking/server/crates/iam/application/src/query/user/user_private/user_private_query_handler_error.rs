use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::{UserIdentityReadModelReaderError, UserReadModelReaderError};

#[derive(Debug, Error)]
pub enum UserPrivateQueryHandlerError {
    #[error("user was not found")]
    NotFound,

    #[error(transparent)]
    UserReadModelReader(#[from] UserReadModelReaderError),

    #[error(transparent)]
    UserIdentityReadModelReader(#[from] UserIdentityReadModelReaderError),
}

impl Retryability for UserPrivateQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::NotFound => false,
            Self::UserReadModelReader(error) => error.is_retryable(),
            Self::UserIdentityReadModelReader(error) => error.is_retryable(),
        }
    }
}
