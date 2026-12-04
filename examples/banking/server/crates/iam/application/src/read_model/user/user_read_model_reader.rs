use appletheia::application::unit_of_work::UnitOfWork;

use super::{UserLookupKey, UserReadModel, UserReadModelReaderError};

#[allow(async_fn_in_trait)]
pub trait UserReadModelReader: Send + Sync {
    type Uow: UnitOfWork;

    async fn find_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        lookup_key: UserLookupKey,
    ) -> Result<Option<UserReadModel>, UserReadModelReaderError>;
}
