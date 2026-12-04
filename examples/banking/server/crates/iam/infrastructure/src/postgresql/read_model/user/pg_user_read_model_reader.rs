use appletheia::{domain::AggregateId, infrastructure::postgresql::PgUnitOfWork};
use banking_iam_application::{UserReadModel, UserReadModelReader, UserReadModelReaderError};
use banking_iam_domain::UserId;
use url::Url;

use super::pg_user_row::PgUserRow;

pub struct PgUserReadModelReader {
    picture_base_url: Url,
}

impl PgUserReadModelReader {
    pub fn new(picture_base_url: Url) -> Self {
        Self { picture_base_url }
    }
}

impl UserReadModelReader for PgUserReadModelReader {
    type Uow = PgUnitOfWork;

    async fn find_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
    ) -> Result<Option<UserReadModel>, UserReadModelReaderError> {
        let row = sqlx::query_as::<_, PgUserRow>(
            "SELECT id, status, username, display_name, bio, picture, identity_ids
             FROM users
             WHERE id = $1 AND status <> 'deleted'",
        )
        .bind(user_id.value())
        .fetch_optional(&mut **uow.transaction_mut())
        .await
        .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;
        row.map(|row| row.try_into_read_model(&self.picture_base_url))
            .transpose()
            .map_err(|source| UserReadModelReaderError::InvalidData(Box::new(source)))
    }
}
