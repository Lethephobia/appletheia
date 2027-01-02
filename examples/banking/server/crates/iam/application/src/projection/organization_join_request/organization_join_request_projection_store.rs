use super::{OrganizationJoinRequestInsertion, OrganizationJoinRequestProjectionStoreError};
use appletheia::application::unit_of_work::UnitOfWork;
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{OrganizationJoinRequestId, OrganizationJoinRequestStatus};

#[allow(async_fn_in_trait)]
pub trait OrganizationJoinRequestProjectionStore: Send + Sync {
    type Uow: UnitOfWork;

    async fn insert_organization_join_request(
        &self,
        uow: &mut Self::Uow,
        insertion: OrganizationJoinRequestInsertion,
    ) -> Result<(), OrganizationJoinRequestProjectionStoreError>;

    async fn update_status_and_resolved_at(
        &self,
        uow: &mut Self::Uow,
        organization_join_request_id: OrganizationJoinRequestId,
        status: OrganizationJoinRequestStatus,
        resolved_at: EventOccurredAt,
    ) -> Result<(), OrganizationJoinRequestProjectionStoreError>;
}
