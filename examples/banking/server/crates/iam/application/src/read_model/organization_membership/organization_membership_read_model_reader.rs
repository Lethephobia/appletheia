use appletheia::application::{read_model::ReadModelWindowRequest, unit_of_work::UnitOfWork};
use banking_iam_domain::OrganizationMembershipId;

use super::{
    OrganizationMembershipListCriteria, OrganizationMembershipListCursor,
    OrganizationMembershipReadModel, OrganizationMembershipReadModelPage,
    OrganizationMembershipReadModelReaderError,
};

#[allow(async_fn_in_trait)]
pub trait OrganizationMembershipReadModelReader: Send + Sync {
    type Uow: UnitOfWork;

    async fn find_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        organization_membership_id: OrganizationMembershipId,
    ) -> Result<Option<OrganizationMembershipReadModel>, OrganizationMembershipReadModelReaderError>;

    async fn list_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        criteria: OrganizationMembershipListCriteria,
        window: ReadModelWindowRequest<OrganizationMembershipListCursor>,
    ) -> Result<OrganizationMembershipReadModelPage, OrganizationMembershipReadModelReaderError>;
}
