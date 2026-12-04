use appletheia::query;

use crate::read_model::UserLookupKey;

#[query(name = "user_public")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserPublicQuery {
    pub lookup_key: UserLookupKey,
}
