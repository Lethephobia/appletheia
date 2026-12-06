use appletheia::{application::read_model::ReadModelWindowRequest, query};

use crate::read_model::{UserListCriteria, UserListCursor};

#[query(name = "user_public_list")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserPublicListQuery {
    pub criteria: UserListCriteria,
    pub window: ReadModelWindowRequest<UserListCursor>,
}
