use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::UserReadModelReaderError;

#[derive(Debug, Error)]
pub enum UserPublicListQueryHandlerError {
    #[error(transparent)]
    UserReadModelReader(#[from] UserReadModelReaderError),
}

impl Retryability for UserPublicListQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::UserReadModelReader(error) => error.is_retryable(),
        }
    }
}
