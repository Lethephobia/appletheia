use appletheia::application::event::EventEnvelopeError;
use thiserror::Error;

use super::UserProjectionStoreError;

#[derive(Debug, Error)]
pub enum UserProjectorError {
    #[error(transparent)]
    EventEnvelope(#[from] EventEnvelopeError),

    #[error(transparent)]
    UserProjectionStore(#[from] UserProjectionStoreError),
}
