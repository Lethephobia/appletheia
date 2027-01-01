use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::{
    OrganizationInvitationReadModelReaderError, OrganizationReadModelReaderError,
    UserReadModelReaderError,
};

#[derive(Debug, Error)]
pub enum OrganizationInvitationPrivateListQueryHandlerError {
    #[error(transparent)]
    OrganizationInvitationReadModelReader(#[from] OrganizationInvitationReadModelReaderError),

    #[error(transparent)]
    OrganizationReadModelReader(#[from] OrganizationReadModelReaderError),

    #[error(transparent)]
    UserReadModelReader(#[from] UserReadModelReaderError),
}

impl Retryability for OrganizationInvitationPrivateListQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::OrganizationInvitationReadModelReader(error) => error.is_retryable(),
            Self::OrganizationReadModelReader(error) => error.is_retryable(),
            Self::UserReadModelReader(error) => error.is_retryable(),
        }
    }
}
