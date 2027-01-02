use super::{OrganizationMembershipInsertion, OrganizationMembershipProjectionStoreError};
use appletheia::application::unit_of_work::UnitOfWork;
use banking_iam_domain::{OrganizationMembershipId, OrganizationMembershipStatus};

#[allow(async_fn_in_trait)]
pub trait OrganizationMembershipProjectionStore: Send + Sync {
    type Uow: UnitOfWork;

    async fn insert_organization_membership(
        &self,
        uow: &mut Self::Uow,
        insertion: OrganizationMembershipInsertion,
    ) -> Result<(), OrganizationMembershipProjectionStoreError>;

    async fn update_status(
        &self,
        uow: &mut Self::Uow,
        organization_membership_id: OrganizationMembershipId,
        status: OrganizationMembershipStatus,
    ) -> Result<(), OrganizationMembershipProjectionStoreError>;
}
