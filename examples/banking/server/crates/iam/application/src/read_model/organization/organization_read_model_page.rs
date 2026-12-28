use appletheia::application::read_model::ReadModelWindow;

use super::{OrganizationListCursor, OrganizationReadModel};

#[derive(Debug)]
pub struct OrganizationReadModelPage {
    pub organizations: Vec<OrganizationReadModel>,
    pub window: Option<ReadModelWindow<OrganizationListCursor>>,
}
