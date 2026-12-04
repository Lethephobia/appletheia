use appletheia::application::event::EventEnvelopeError;
use thiserror::Error;

use super::UserProjectionStoreError;
use crate::read_model::UserIdentityReadModelIdError;

#[derive(Debug, Error)]
pub enum UserProjectorError {
    #[error(transparent)]
    EventEnvelope(#[from] EventEnvelopeError),

    #[error(transparent)]
    UserProjectionStore(#[from] UserProjectionStoreError),

    #[error(transparent)]
    UserIdentityReadModelId(#[from] UserIdentityReadModelIdError),
}
