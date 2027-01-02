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

    async fn update_issuance(
        &self,
        uow: &mut Self::Uow,
        organization_invitation_id: OrganizationInvitationId,
        issuer: OrganizationInvitationIssuer,
        issued_at: EventOccurredAt,
        expires_at: OrganizationInvitationExpiresAt,
    ) -> Result<(), OrganizationInvitationProjectionStoreError>;

    async fn resolve(
        &self,
        uow: &mut Self::Uow,
        organization_invitation_id: OrganizationInvitationId,
        status: OrganizationInvitationStatus,
        resolved_at: EventOccurredAt,
    ) -> Result<(), OrganizationInvitationProjectionStoreError>;
}
