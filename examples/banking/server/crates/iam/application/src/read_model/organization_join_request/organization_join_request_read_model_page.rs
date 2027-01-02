use appletheia::application::read_model::ReadModelWindow;

use super::{OrganizationJoinRequestListCursor, OrganizationJoinRequestReadModel};

#[derive(Debug)]
pub struct OrganizationJoinRequestReadModelPage {
    pub join_requests: Vec<OrganizationJoinRequestReadModel>,
    pub window: Option<ReadModelWindow<OrganizationJoinRequestListCursor>>,
}
