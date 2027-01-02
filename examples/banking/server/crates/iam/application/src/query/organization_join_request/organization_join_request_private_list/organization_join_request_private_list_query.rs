use appletheia::{application::read_model::ReadModelWindowRequest, query};

use crate::read_model::{OrganizationJoinRequestListCriteria, OrganizationJoinRequestListCursor};

#[query(name = "organization_join_request_private_list")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationJoinRequestPrivateListQuery {
    pub criteria: OrganizationJoinRequestListCriteria,
    pub window: ReadModelWindowRequest<OrganizationJoinRequestListCursor>,
}
