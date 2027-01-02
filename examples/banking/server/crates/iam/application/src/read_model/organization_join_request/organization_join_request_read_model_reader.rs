use appletheia::application::{read_model::ReadModelWindowRequest, unit_of_work::UnitOfWork};
use banking_iam_domain::OrganizationJoinRequestId;

use super::{
    OrganizationJoinRequestListCriteria, OrganizationJoinRequestListCursor,
    OrganizationJoinRequestReadModel, OrganizationJoinRequestReadModelPage,
    OrganizationJoinRequestReadModelReaderError,
};

#[allow(async_fn_in_trait)]
pub trait OrganizationJoinRequestReadModelReader: Send + Sync {
    type Uow: UnitOfWork;

    async fn find(
        &self,
        uow: &mut Self::Uow,
        organization_join_request_id: OrganizationJoinRequestId,
    ) -> Result<Option<OrganizationJoinRequestReadModel>, OrganizationJoinRequestReadModelReaderError>;

    async fn list(
        &self,
        uow: &mut Self::Uow,
        criteria: OrganizationJoinRequestListCriteria,
        window: ReadModelWindowRequest<OrganizationJoinRequestListCursor>,
    ) -> Result<OrganizationJoinRequestReadModelPage, OrganizationJoinRequestReadModelReaderError>;
}
