use appletheia::infrastructure::postgresql::PgUnitOfWork;
use banking_iam_application::{
    UserIdentityReadModel, UserIdentityReadModelId, UserIdentityReadModelReader,
    UserIdentityReadModelReaderError,
};

use super::pg_user_identity_row::PgUserIdentityRow;

pub struct PgUserIdentityReadModelReader;

impl UserIdentityReadModelReader for PgUserIdentityReadModelReader {
    type Uow = PgUnitOfWork;

    async fn find_by_ids(
        &self,
        uow: &mut Self::Uow,
        ids: &[UserIdentityReadModelId],
    ) -> Result<Vec<UserIdentityReadModel>, UserIdentityReadModelReaderError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let values: Vec<_> = ids.iter().map(UserIdentityReadModelId::value).collect();
        let rows = sqlx::query_as::<_, PgUserIdentityRow>(
            "SELECT id, user_id, provider, subject, email
             FROM user_identities
             WHERE id = ANY($1)
             ORDER BY array_position($1, id)",
        )
        .bind(&values)
        .fetch_all(&mut **uow.transaction_mut())
        .await
        .map_err(|source| UserIdentityReadModelReaderError::Persistence(Box::new(source)))?;
        rows.into_iter()
            .map(UserIdentityReadModel::try_from)
            .collect::<Result<_, _>>()
            .map_err(|source| UserIdentityReadModelReaderError::InvalidData(Box::new(source)))
    }
}
