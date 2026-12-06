use appletheia::{application::read_model::ReadModelWindowRequest, query};

use crate::read_model::UserListCursor;

#[query(name = "user_public_list")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserPublicListQuery {
    pub window: ReadModelWindowRequest<UserListCursor>,
}
