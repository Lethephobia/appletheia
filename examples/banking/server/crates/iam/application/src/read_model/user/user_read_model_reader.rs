use appletheia::application::unit_of_work::UnitOfWork;
use banking_iam_domain::UserId;

use super::{UserReadModel, UserReadModelReaderError};

#[allow(async_fn_in_trait)]
pub trait UserReadModelReader: Send + Sync {
    type Uow: UnitOfWork;

    async fn find_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
    ) -> Result<Option<UserReadModel>, UserReadModelReaderError>;
}
