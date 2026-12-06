use appletheia::application::read_model::ReadModelWindow;

use super::{UserListCursor, UserReadModel};

#[derive(Debug)]
pub struct UserReadModelPage {
    pub users: Vec<UserReadModel>,
    pub window: Option<ReadModelWindow<UserListCursor>>,
}
