use super::{UserIdentityInsertion, UserIdentityProjectionStoreError};
use crate::read_model::UserIdentityReadModelId;
use appletheia::application::unit_of_work::UnitOfWork;
use banking_shared_kernel_domain::contact::Email;

#[allow(async_fn_in_trait)]
pub trait UserIdentityProjectionStore: Send + Sync {
    type Uow: UnitOfWork;

    async fn insert_identity(
        &self,
        uow: &mut Self::Uow,
        insertion: UserIdentityInsertion,
    ) -> Result<(), UserIdentityProjectionStoreError>;

    async fn update_identity_email(
        &self,
        uow: &mut Self::Uow,
        id: UserIdentityReadModelId,
        email: &Option<Email>,
    ) -> Result<(), UserIdentityProjectionStoreError>;
}
