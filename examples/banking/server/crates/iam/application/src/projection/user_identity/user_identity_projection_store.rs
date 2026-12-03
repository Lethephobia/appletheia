use super::UserIdentityProjectionStoreError;
use crate::read_model::UserIdentityReadModelId;
use appletheia::application::unit_of_work::UnitOfWork;
use banking_iam_domain::{UserId, UserIdentityProvider, UserIdentitySubject};
use banking_shared_kernel_domain::contact::Email;

#[allow(async_fn_in_trait)]
pub trait UserIdentityProjectionStore: Send + Sync {
    type Uow: UnitOfWork;

    async fn insert_identity(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        id: UserIdentityReadModelId,
        provider: &UserIdentityProvider,
        subject: &UserIdentitySubject,
        email: &Option<Email>,
    ) -> Result<(), UserIdentityProjectionStoreError>;

    async fn set_identity_email(
        &self,
        uow: &mut Self::Uow,
        id: UserIdentityReadModelId,
        email: &Option<Email>,
    ) -> Result<(), UserIdentityProjectionStoreError>;
}
