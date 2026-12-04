use appletheia::query;
use banking_iam_domain::UserId;

#[query(name = "user_public")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserPublicQuery {
    pub user_id: UserId,
}
