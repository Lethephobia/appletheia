use appletheia::application::read_model::ReadModelWindow;

use super::{OrganizationInvitationListCursor, OrganizationInvitationReadModel};

#[derive(Debug)]
pub struct OrganizationInvitationReadModelPage {
    pub invitations: Vec<OrganizationInvitationReadModel>,
    pub window: Option<ReadModelWindow<OrganizationInvitationListCursor>>,
}
