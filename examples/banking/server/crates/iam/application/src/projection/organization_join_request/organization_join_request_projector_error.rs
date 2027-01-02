use appletheia::application::event::EventEnvelopeError;
use thiserror::Error;

use super::OrganizationJoinRequestProjectionStoreError;

#[derive(Debug, Error)]
pub enum OrganizationJoinRequestProjectorError {
    #[error(transparent)]
    EventEnvelope(#[from] EventEnvelopeError),

    #[error(transparent)]
    OrganizationJoinRequestProjectionStore(#[from] OrganizationJoinRequestProjectionStoreError),
}
