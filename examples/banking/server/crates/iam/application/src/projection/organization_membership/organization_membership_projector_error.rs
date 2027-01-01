use appletheia::application::event::EventEnvelopeError;
use thiserror::Error;

use super::OrganizationMembershipProjectionStoreError;

#[derive(Debug, Error)]
pub enum OrganizationMembershipProjectorError {
    #[error(transparent)]
    EventEnvelope(#[from] EventEnvelopeError),

    #[error(transparent)]
    OrganizationMembershipProjectionStore(#[from] OrganizationMembershipProjectionStoreError),
}
