use appletheia::application::event::EventEnvelopeError;
use thiserror::Error;

use super::OrganizationInvitationProjectionStoreError;

#[derive(Debug, Error)]
pub enum OrganizationInvitationProjectorError {
    #[error(transparent)]
    EventEnvelope(#[from] EventEnvelopeError),

    #[error(transparent)]
    OrganizationInvitationProjectionStore(#[from] OrganizationInvitationProjectionStoreError),
}
