use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::UserReadModelReaderError;

#[derive(Debug, Error)]
pub enum UserPublicQueryHandlerError {
    #[error("user was not found")]
    NotFound,

    #[error(transparent)]
    UserReadModelReader(#[from] UserReadModelReaderError),
}

impl Retryability for UserPublicQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::NotFound => false,
            Self::UserReadModelReader(error) => error.is_retryable(),
        }
    }
}
