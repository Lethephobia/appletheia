use appletheia::{domain::AggregateId, infrastructure::postgresql::PgUnitOfWork};
use banking_iam_application::{
    UserIdentityInsertion, UserIdentityProjectionStore, UserIdentityProjectionStoreError,
    UserIdentityReadModelId,
};
use banking_shared_kernel_domain::contact::Email;

pub struct PgUserIdentityProjectionStore;

impl UserIdentityProjectionStore for PgUserIdentityProjectionStore {
    type Uow = PgUnitOfWork;

    async fn insert_identity(
        &self,
        uow: &mut Self::Uow,
        insertion: UserIdentityInsertion,
    ) -> Result<(), UserIdentityProjectionStoreError> {
        sqlx::query(
            "INSERT INTO user_identities (id, user_id, provider, subject, email)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(insertion.id.value())
        .bind(insertion.user_id.value())
        .bind(insertion.provider.value())
        .bind(insertion.subject.value())
        .bind(insertion.email.as_ref().map(Email::value))
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| UserIdentityProjectionStoreError::Persistence(Box::new(source)))?;
        Ok(())
    }

    async fn update_identity_email(
        &self,
        uow: &mut Self::Uow,
        id: UserIdentityReadModelId,
        email: &Option<Email>,
    ) -> Result<(), UserIdentityProjectionStoreError> {
        let result = sqlx::query("UPDATE user_identities SET email = $2 WHERE id = $1")
            .bind(id.value())
            .bind(email.as_ref().map(Email::value))
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserIdentityProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(UserIdentityProjectionStoreError::NotFound);
        }
        Ok(())
    }
}
