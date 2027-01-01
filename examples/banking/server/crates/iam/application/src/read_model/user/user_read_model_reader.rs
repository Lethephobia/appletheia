use appletheia::application::{read_model::ReadModelWindowRequest, unit_of_work::UnitOfWork};
use banking_iam_domain::UserId;

use super::{
    UserListCriteria, UserListCursor, UserLookupKey, UserReadModel, UserReadModelPage,
    UserReadModelReaderError,
};

#[allow(async_fn_in_trait)]
pub trait UserReadModelReader: Send + Sync {
    type Uow: UnitOfWork;

    async fn find_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        lookup_key: UserLookupKey,
    ) -> Result<Option<UserReadModel>, UserReadModelReaderError>;

    async fn find_by_ids_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        ids: &[UserId],
    ) -> Result<Vec<UserReadModel>, UserReadModelReaderError>;

    async fn list_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        criteria: UserListCriteria,
        window: ReadModelWindowRequest<UserListCursor>,
    ) -> Result<UserReadModelPage, UserReadModelReaderError>;
}
