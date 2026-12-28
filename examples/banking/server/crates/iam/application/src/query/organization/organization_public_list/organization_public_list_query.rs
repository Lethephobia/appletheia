use appletheia::{application::read_model::ReadModelWindowRequest, query};

use crate::read_model::{OrganizationListCriteria, OrganizationListCursor};

#[query(name = "organization_public_list")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationPublicListQuery {
    pub criteria: OrganizationListCriteria,
    pub window: ReadModelWindowRequest<OrganizationListCursor>,
}
