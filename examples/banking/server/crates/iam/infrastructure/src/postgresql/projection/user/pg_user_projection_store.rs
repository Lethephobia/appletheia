use appletheia::{
    domain::{AggregateId, EventOccurredAt},
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    UserIdentityReadModelId, UserProjectionStore, UserProjectionStoreError,
};
use banking_iam_domain::{UserBio, UserDisplayName, UserId, UserPictureRef, UserStatus, Username};
use jiff_sqlx::ToSqlx;

pub struct PgUserProjectionStore;

impl PgUserProjectionStore {
    fn status_value(status: UserStatus) -> &'static str {
        match status {
            UserStatus::Active => "active",
            UserStatus::Inactive => "inactive",
            UserStatus::Deleted => "deleted",
        }
    }
}

impl UserProjectionStore for PgUserProjectionStore {
    type Uow = PgUnitOfWork;

    async fn insert_user(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        status: UserStatus,
        created_at: EventOccurredAt,
    ) -> Result<(), UserProjectionStoreError> {
        sqlx::query("INSERT INTO users (id, status, created_at) VALUES ($1, $2, $3)")
            .bind(user_id.value())
            .bind(Self::status_value(status))
            .bind(created_at.value().to_sqlx())
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserProjectionStoreError::Persistence(Box::new(source)))?;
        Ok(())
    }

    async fn add_identity(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        identity_id: UserIdentityReadModelId,
    ) -> Result<(), UserProjectionStoreError> {
        let result = sqlx::query(
            "UPDATE users
             SET identity_ids = array_append(identity_ids, $2)
             WHERE id = $1",
        )
        .bind(user_id.value())
        .bind(identity_id.value())
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| UserProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(UserProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_status(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        status: UserStatus,
    ) -> Result<(), UserProjectionStoreError> {
        let result = sqlx::query("UPDATE users SET status = $2 WHERE id = $1")
            .bind(user_id.value())
            .bind(Self::status_value(status))
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(UserProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_username(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        username: &Username,
    ) -> Result<(), UserProjectionStoreError> {
        let result = sqlx::query("UPDATE users SET username = $2 WHERE id = $1")
            .bind(user_id.value())
            .bind(username.value())
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(UserProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_display_name(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        display_name: &UserDisplayName,
    ) -> Result<(), UserProjectionStoreError> {
        let result = sqlx::query("UPDATE users SET display_name = $2 WHERE id = $1")
            .bind(user_id.value())
            .bind(display_name.value())
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(UserProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_bio(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        bio: &Option<UserBio>,
    ) -> Result<(), UserProjectionStoreError> {
        let result = sqlx::query("UPDATE users SET bio = $2 WHERE id = $1")
            .bind(user_id.value())
            .bind(bio.as_ref().map(UserBio::value))
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(UserProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_picture(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        picture: &Option<UserPictureRef>,
    ) -> Result<(), UserProjectionStoreError> {
        let result = sqlx::query("UPDATE users SET picture = $2 WHERE id = $1")
            .bind(user_id.value())
            .bind(picture.as_ref().map(sqlx::types::Json))
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(UserProjectionStoreError::NotFound);
        }
        Ok(())
    }
}
