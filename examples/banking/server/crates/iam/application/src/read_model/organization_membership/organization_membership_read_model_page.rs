use appletheia::application::read_model::ReadModelWindow;

use super::{OrganizationMembershipListCursor, OrganizationMembershipReadModel};

#[derive(Debug)]
pub struct OrganizationMembershipReadModelPage {
    pub memberships: Vec<OrganizationMembershipReadModel>,
    pub window: Option<ReadModelWindow<OrganizationMembershipListCursor>>,
}
