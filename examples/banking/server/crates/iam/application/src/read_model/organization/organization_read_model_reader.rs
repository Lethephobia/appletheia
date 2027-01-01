use appletheia::application::{read_model::ReadModelWindowRequest, unit_of_work::UnitOfWork};
use banking_iam_domain::OrganizationId;

use super::{
    OrganizationListCriteria, OrganizationListCursor, OrganizationLookupKey, OrganizationReadModel,
    OrganizationReadModelPage, OrganizationReadModelReaderError,
};

#[allow(async_fn_in_trait)]
pub trait OrganizationReadModelReader: Send + Sync {
    type Uow: UnitOfWork;

    async fn find_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        lookup_key: OrganizationLookupKey,
    ) -> Result<Option<OrganizationReadModel>, OrganizationReadModelReaderError>;

    async fn find_by_ids_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        ids: &[OrganizationId],
    ) -> Result<Vec<OrganizationReadModel>, OrganizationReadModelReaderError>;

    async fn list_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        criteria: OrganizationListCriteria,
        window: ReadModelWindowRequest<OrganizationListCursor>,
    ) -> Result<OrganizationReadModelPage, OrganizationReadModelReaderError>;
}
