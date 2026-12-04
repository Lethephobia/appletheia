use appletheia::application::unit_of_work::UnitOfWork;

use super::{UserIdentityReadModel, UserIdentityReadModelId, UserIdentityReadModelReaderError};

#[allow(async_fn_in_trait)]
pub trait UserIdentityReadModelReader: Send + Sync {
    type Uow: UnitOfWork;

    async fn find_by_ids(
        &self,
        uow: &mut Self::Uow,
        ids: &[UserIdentityReadModelId],
    ) -> Result<Vec<UserIdentityReadModel>, UserIdentityReadModelReaderError>;
}
