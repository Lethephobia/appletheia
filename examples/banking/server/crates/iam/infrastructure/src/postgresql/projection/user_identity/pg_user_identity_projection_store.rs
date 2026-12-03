use appletheia::{domain::AggregateId, infrastructure::postgresql::PgUnitOfWork};
use banking_iam_application::{
    UserIdentityProjectionStore, UserIdentityProjectionStoreError, UserIdentityReadModelId,
};
use banking_iam_domain::{UserId, UserIdentityProvider, UserIdentitySubject};
use banking_shared_kernel_domain::contact::Email;

pub struct PgUserIdentityProjectionStore;

impl UserIdentityProjectionStore for PgUserIdentityProjectionStore {
    type Uow = PgUnitOfWork;

    async fn insert_identity(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        id: UserIdentityReadModelId,
        provider: &UserIdentityProvider,
        subject: &UserIdentitySubject,
        email: &Option<Email>,
    ) -> Result<(), UserIdentityProjectionStoreError> {
        sqlx::query(
            "INSERT INTO user_identities (id, user_id, provider, subject, email)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(id.value())
        .bind(user_id.value())
        .bind(provider.value())
        .bind(subject.value())
        .bind(email.as_ref().map(Email::value))
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| UserIdentityProjectionStoreError::Persistence(Box::new(source)))?;
        Ok(())
    }

    async fn set_identity_email(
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
