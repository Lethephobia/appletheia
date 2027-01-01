use appletheia::application::{read_model::ReadModelWindowRequest, unit_of_work::UnitOfWork};
use banking_iam_domain::OrganizationInvitationId;

use super::{
    OrganizationInvitationListCriteria, OrganizationInvitationListCursor,
    OrganizationInvitationReadModel, OrganizationInvitationReadModelPage,
    OrganizationInvitationReadModelReaderError,
};

#[allow(async_fn_in_trait)]
pub trait OrganizationInvitationReadModelReader: Send + Sync {
    type Uow: UnitOfWork;

    async fn find(
        &self,
        uow: &mut Self::Uow,
        organization_invitation_id: OrganizationInvitationId,
    ) -> Result<Option<OrganizationInvitationReadModel>, OrganizationInvitationReadModelReaderError>;

    async fn list(
        &self,
        uow: &mut Self::Uow,
        criteria: OrganizationInvitationListCriteria,
        window: ReadModelWindowRequest<OrganizationInvitationListCursor>,
    ) -> Result<OrganizationInvitationReadModelPage, OrganizationInvitationReadModelReaderError>;
}
