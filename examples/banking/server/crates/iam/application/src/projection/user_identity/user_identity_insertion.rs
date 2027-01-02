use crate::read_model::UserIdentityReadModelId;
use banking_iam_domain::{UserId, UserIdentityProvider, UserIdentitySubject};
use banking_shared_kernel_domain::contact::Email;

pub struct UserIdentityInsertion {
    pub id: UserIdentityReadModelId,
    pub user_id: UserId,
    pub provider: UserIdentityProvider,
    pub subject: UserIdentitySubject,
    pub email: Option<Email>,
}
