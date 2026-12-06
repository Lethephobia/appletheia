use std::cmp::Ordering;

use appletheia::application::read_model::ReadModelWindowSort;
use banking_iam_application::{
    UserIdentityReadModelId, UserListCursor, UserListSortKey, UserReadModel,
};
use banking_iam_domain::{
    UserBio, UserDisplayName, UserId, UserPictureRef, UserPictureUrl, UserStatus, Username,
};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::FromRow;
use url::Url;
use uuid::Uuid;

use super::pg_user_row_error::PgUserRowError;

#[derive(FromRow)]
pub(super) struct PgUserRow {
    #[sqlx(try_from = "Uuid")]
    id: UserId,
    status: String,
    created_at: DateTime<Utc>,
    username: Option<String>,
    display_name: Option<String>,
    bio: Option<String>,
    picture: Option<Value>,
    identity_ids: Vec<Uuid>,
}

impl PgUserRow {
    pub(super) fn cursor(&self, sort: ReadModelWindowSort<UserListSortKey>) -> UserListCursor {
        match sort.key {
            UserListSortKey::Id => UserListCursor::Id {
                user_id: self.id,
                direction: sort.direction,
            },
            UserListSortKey::CreatedAt => UserListCursor::CreatedAt {
                created_at: self.created_at.into(),
                user_id: self.id,
                direction: sort.direction,
            },
        }
    }

    pub(super) fn cmp_cursor(&self, cursor: UserListCursor) -> Ordering {
        match cursor {
            UserListCursor::Id { user_id, .. } => self.id.cmp(&user_id),
            UserListCursor::CreatedAt {
                created_at,
                user_id,
                ..
            } => (self.created_at, self.id).cmp(&(created_at.value(), user_id)),
        }
    }

    pub(super) fn try_into_read_model(
        self,
        picture_base_url: &Url,
    ) -> Result<UserReadModel, PgUserRowError> {
        let status = match self.status.as_str() {
            "active" => UserStatus::Active,
            "inactive" => UserStatus::Inactive,
            "deleted" => UserStatus::Deleted,
            _ => return Err(PgUserRowError::UnknownStatus(self.status)),
        };
        let picture = match self
            .picture
            .map(serde_json::from_value::<UserPictureRef>)
            .transpose()?
        {
            Some(UserPictureRef::ExternalUrl(url)) => Some(url),
            Some(UserPictureRef::ObjectName(name)) => {
                let mut url = picture_base_url.clone();
                url.path_segments_mut()
                    .map_err(|()| PgUserRowError::InvalidPictureBaseUrl)?
                    .pop_if_empty()
                    .extend(name.value().split('/'));
                Some(UserPictureUrl::new(url))
            }
            None => None,
        };
        Ok(UserReadModel {
            id: self.id,
            status,
            created_at: self.created_at.into(),
            username: self.username.map(Username::try_from).transpose()?,
            display_name: self
                .display_name
                .map(UserDisplayName::try_from)
                .transpose()?,
            bio: self.bio.map(UserBio::try_from).transpose()?,
            picture,
            identities: self
                .identity_ids
                .into_iter()
                .map(UserIdentityReadModelId::try_from)
                .collect::<Result<_, _>>()?,
        })
    }
}
