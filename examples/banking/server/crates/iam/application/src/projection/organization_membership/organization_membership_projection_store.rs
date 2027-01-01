use super::OrganizationMembershipProjectionStoreError;
use appletheia::application::unit_of_work::UnitOfWork;
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationId, OrganizationMembershipId, OrganizationMembershipStatus, UserId,
};

#[allow(async_fn_in_trait)]
pub trait OrganizationMembershipProjectionStore: Send + Sync {
    type Uow: UnitOfWork;

    async fn insert_organization_membership(
        &self,
        uow: &mut Self::Uow,
        organization_membership_id: OrganizationMembershipId,
        created_at: EventOccurredAt,
        organization_id: OrganizationId,
        user_id: UserId,
    ) -> Result<(), OrganizationMembershipProjectionStoreError>;

    async fn set_status(
        &self,
        uow: &mut Self::Uow,
        organization_membership_id: OrganizationMembershipId,
        status: OrganizationMembershipStatus,
    ) -> Result<(), OrganizationMembershipProjectionStoreError>;
}
