use super::UserProjectionStoreError;
use crate::read_model::UserIdentityReadModelId;
use appletheia::application::unit_of_work::UnitOfWork;
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{UserBio, UserDisplayName, UserId, UserPictureRef, UserStatus, Username};

#[allow(async_fn_in_trait)]
pub trait UserProjectionStore: Send + Sync {
    type Uow: UnitOfWork;

    async fn insert_user(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        status: UserStatus,
        created_at: EventOccurredAt,
    ) -> Result<(), UserProjectionStoreError>;

    async fn add_identity(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        identity_id: UserIdentityReadModelId,
    ) -> Result<(), UserProjectionStoreError>;

    async fn set_status(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        status: UserStatus,
    ) -> Result<(), UserProjectionStoreError>;

    async fn set_username(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        username: &Username,
    ) -> Result<(), UserProjectionStoreError>;

    async fn set_display_name(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        display_name: &UserDisplayName,
    ) -> Result<(), UserProjectionStoreError>;

    async fn set_bio(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        bio: &Option<UserBio>,
    ) -> Result<(), UserProjectionStoreError>;

    async fn set_picture(
        &self,
        uow: &mut Self::Uow,
        user_id: UserId,
        picture: &Option<UserPictureRef>,
    ) -> Result<(), UserProjectionStoreError>;
}
