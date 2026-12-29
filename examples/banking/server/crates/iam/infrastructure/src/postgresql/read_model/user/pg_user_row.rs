use std::cmp::Ordering;

use appletheia::{application::read_model::ReadModelWindowSortDirection, domain::AggregateId};
use banking_iam_application::{
    UserIdentityReadModelId, UserListCursor, UserListSortKey, UserReadModel,
};
use banking_iam_domain::{
    UserBio, UserDisplayName, UserId, UserPictureRef, UserPictureUrl, UserStatus, Username,
};
use jiff_sqlx::{Timestamp, ToSqlx};
use serde_json::Value;
use sqlx::{FromRow, Postgres, QueryBuilder};
use url::Url;
use uuid::Uuid;

use super::super::pg_window_row::PgWindowRow;
use super::pg_user_row_error::PgUserRowError;

#[derive(FromRow)]
pub(super) struct PgUserRow {
    #[sqlx(try_from = "Uuid")]
    id: UserId,
    status: String,
    created_at: Timestamp,
    username: Option<String>,
    display_name: Option<String>,
    bio: Option<String>,
    picture: Option<Value>,
    identity_ids: Vec<Uuid>,
}

impl PgUserRow {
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
            created_at: self.created_at.to_jiff().into(),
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

impl PgWindowRow for PgUserRow {
    type SortKey = UserListSortKey;
    type Cursor = UserListCursor;

    fn order_by(key: Self::SortKey, direction: ReadModelWindowSortDirection) -> &'static str {
        match (key, direction) {
            (UserListSortKey::Id, ReadModelWindowSortDirection::Asc) => " ORDER BY id ASC",
            (UserListSortKey::Id, ReadModelWindowSortDirection::Desc) => " ORDER BY id DESC",
            (UserListSortKey::CreatedAt, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY created_at ASC, id ASC"
            }
            (UserListSortKey::CreatedAt, ReadModelWindowSortDirection::Desc) => {
                " ORDER BY created_at DESC, id DESC"
            }
        }
    }

    fn push_cursor_condition(
        query: &mut QueryBuilder<Postgres>,
        cursor: Self::Cursor,
        operator: &'static str,
    ) {
        match cursor {
            UserListCursor::Id { user_id, .. } => {
                query.push("id").push(operator).push_bind(user_id.value());
            }
            UserListCursor::CreatedAt {
                created_at,
                user_id,
                ..
            } => {
                query
                    .push("(created_at, id)")
                    .push(operator)
                    .push("(")
                    .push_bind(created_at.value().to_sqlx())
                    .push(", ")
                    .push_bind(user_id.value())
                    .push(")");
            }
        }
    }

    fn cmp_cursor(&self, cursor: Self::Cursor) -> Ordering {
        match cursor {
            UserListCursor::Id { user_id, .. } => self.id.cmp(&user_id),
            UserListCursor::CreatedAt {
                created_at,
                user_id,
                ..
            } => (self.created_at.to_jiff(), self.id).cmp(&(created_at.value(), user_id)),
        }
    }
}
