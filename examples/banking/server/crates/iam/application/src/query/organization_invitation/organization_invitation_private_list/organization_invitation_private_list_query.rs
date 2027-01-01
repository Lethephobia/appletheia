use appletheia::{application::read_model::ReadModelWindowRequest, query};

use crate::read_model::{OrganizationInvitationListCriteria, OrganizationInvitationListCursor};

#[query(name = "organization_invitation_private_list")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationInvitationPrivateListQuery {
    pub criteria: OrganizationInvitationListCriteria,
    pub window: ReadModelWindowRequest<OrganizationInvitationListCursor>,
}
