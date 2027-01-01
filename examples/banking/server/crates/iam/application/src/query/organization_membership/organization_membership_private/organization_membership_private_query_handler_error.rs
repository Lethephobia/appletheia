use appletheia::application::Retryability;
use thiserror::Error;

use crate::read_model::{
    OrganizationMembershipReadModelReaderError, OrganizationReadModelReaderError,
    UserReadModelReaderError,
};

#[derive(Debug, Error)]
pub enum OrganizationMembershipPrivateQueryHandlerError {
    #[error("organization membership was not found")]
    NotFound,

    #[error(transparent)]
    OrganizationMembershipReadModelReader(#[from] OrganizationMembershipReadModelReaderError),

    #[error(transparent)]
    OrganizationReadModelReader(#[from] OrganizationReadModelReaderError),

    #[error(transparent)]
    UserReadModelReader(#[from] UserReadModelReaderError),
}

impl Retryability for OrganizationMembershipPrivateQueryHandlerError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::NotFound => false,
            Self::OrganizationMembershipReadModelReader(error) => error.is_retryable(),
            Self::OrganizationReadModelReader(error) => error.is_retryable(),
            Self::UserReadModelReader(error) => error.is_retryable(),
        }
    }
}
