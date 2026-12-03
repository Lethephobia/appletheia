use appletheia::application::event::EventEnvelopeError;
use thiserror::Error;

use super::UserIdentityProjectionStoreError;
use crate::read_model::UserIdentityReadModelIdError;

#[derive(Debug, Error)]
pub enum UserIdentityProjectorError {
    #[error(transparent)]
    EventEnvelope(#[from] EventEnvelopeError),

    #[error(transparent)]
    UserIdentityProjectionStore(#[from] UserIdentityProjectionStoreError),

    #[error(transparent)]
    UserIdentityReadModelId(#[from] UserIdentityReadModelIdError),
}
