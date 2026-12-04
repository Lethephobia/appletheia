use appletheia::query;
use banking_iam_domain::UserId;

#[query(name = "user_private")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserPrivateQuery {
    pub user_id: UserId,
}
