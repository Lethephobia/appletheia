use appletheia::application::event::EventEnvelopeError;
use thiserror::Error;

use super::OrganizationProjectionStoreError;

#[derive(Debug, Error)]
pub enum OrganizationProjectorError {
    #[error(transparent)]
    EventEnvelope(#[from] EventEnvelopeError),

    #[error(transparent)]
    OrganizationProjectionStore(#[from] OrganizationProjectionStoreError),
}
