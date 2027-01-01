use appletheia::{application::read_model::ReadModelWindowRequest, query};

use crate::read_model::{OrganizationMembershipListCriteria, OrganizationMembershipListCursor};

#[query(name = "organization_membership_private_list")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationMembershipPrivateListQuery {
    pub criteria: OrganizationMembershipListCriteria,
    pub window: ReadModelWindowRequest<OrganizationMembershipListCursor>,
}
