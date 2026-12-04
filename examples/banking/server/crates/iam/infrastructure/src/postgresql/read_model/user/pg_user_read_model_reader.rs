use appletheia::{domain::AggregateId, infrastructure::postgresql::PgUnitOfWork};
use banking_iam_application::{
    UserLookupKey, UserReadModel, UserReadModelReader, UserReadModelReaderError,
};
use sqlx::{Postgres, QueryBuilder};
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
        lookup_key: UserLookupKey,
    ) -> Result<Option<UserReadModel>, UserReadModelReaderError> {
        let mut query = QueryBuilder::<Postgres>::new(
            "SELECT id, status, username, display_name, bio, picture, identity_ids
             FROM users
             WHERE status <> 'deleted' AND ",
        );
        match &lookup_key {
            UserLookupKey::Id(id) => query.push("id = ").push_bind(id.value()),
            UserLookupKey::Username(username) => {
                query.push("username = ").push_bind(username.value())
            }
        };
        let mut rows = query
            .push(" LIMIT 2")
            .build_query_as::<PgUserRow>()
            .fetch_all(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;
        if rows.len() > 1 {
            return Err(UserReadModelReaderError::AmbiguousUsername);
        }
        let row = rows.pop();
        row.map(|row| row.try_into_read_model(&self.picture_base_url))
            .transpose()
            .map_err(|source| UserReadModelReaderError::InvalidData(Box::new(source)))
    }
}
