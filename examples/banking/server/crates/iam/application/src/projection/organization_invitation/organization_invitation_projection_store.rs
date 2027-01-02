use super::{OrganizationInvitationInsertion, OrganizationInvitationProjectionStoreError};
use appletheia::application::unit_of_work::UnitOfWork;
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationInvitationExpiresAt, OrganizationInvitationId, OrganizationInvitationIssuer,
    OrganizationInvitationStatus,
};

#[allow(async_fn_in_trait)]
pub trait OrganizationInvitationProjectionStore: Send + Sync {
    type Uow: UnitOfWork;

    async fn insert_organization_invitation(
        &self,
        uow: &mut Self::Uow,
        insertion: OrganizationInvitationInsertion,
    ) -> Result<(), OrganizationInvitationProjectionStoreError>;

    async fn update_issuer_and_issued_at_and_expires_at(
        &self,
        uow: &mut Self::Uow,
        organization_invitation_id: OrganizationInvitationId,
        issuer: OrganizationInvitationIssuer,
        issued_at: EventOccurredAt,
        expires_at: OrganizationInvitationExpiresAt,
    ) -> Result<(), OrganizationInvitationProjectionStoreError>;

    async fn update_status_and_resolved_at(
        &self,
        uow: &mut Self::Uow,
        organization_invitation_id: OrganizationInvitationId,
        status: OrganizationInvitationStatus,
        resolved_at: EventOccurredAt,
    ) -> Result<(), OrganizationInvitationProjectionStoreError>;
}
