use std::cmp::Ordering;

use appletheia::{application::read_model::ReadModelWindowSortDirection, domain::AggregateId};
use banking_iam_application::{
    OrganizationListCursor, OrganizationListSortKey, OrganizationReadModel,
};
use banking_iam_domain::{
    OrganizationDescription, OrganizationDisplayName, OrganizationHandle, OrganizationId,
    OrganizationOwner, OrganizationPictureRef, OrganizationPictureUrl, OrganizationStatus,
    OrganizationWebsiteUrl, UserId,
};
use jiff_sqlx::{Timestamp, ToSqlx};
use serde_json::Value;
use sqlx::{FromRow, Postgres, QueryBuilder};
use url::Url;
use uuid::Uuid;

use super::super::pg_window_row::PgWindowRow;
use super::pg_organization_row_error::PgOrganizationRowError;

#[derive(FromRow)]
pub(super) struct PgOrganizationRow {
    #[sqlx(try_from = "Uuid")]
    id: OrganizationId,
    status: String,
    created_at: Timestamp,
    #[sqlx(try_from = "Uuid")]
    owner_user_id: UserId,
    handle: String,
    display_name: String,
    description: Option<String>,
    website_url: Option<String>,
    picture: Option<Value>,
}

impl PgOrganizationRow {
    pub(super) fn try_into_read_model(
        self,
        picture_base_url: &Url,
    ) -> Result<OrganizationReadModel, PgOrganizationRowError> {
        let status = match self.status.as_str() {
            "active" => OrganizationStatus::Active,
            "deleted" => OrganizationStatus::Deleted,
            _ => return Err(PgOrganizationRowError::UnknownStatus(self.status)),
        };
        let picture = match self
            .picture
            .map(serde_json::from_value::<OrganizationPictureRef>)
            .transpose()?
        {
            Some(OrganizationPictureRef::ExternalUrl(url)) => Some(url),
            Some(OrganizationPictureRef::ObjectName(name)) => {
                let mut url = picture_base_url.clone();
                url.path_segments_mut()
                    .map_err(|()| PgOrganizationRowError::InvalidPictureBaseUrl)?
                    .pop_if_empty()
                    .extend(name.value().split('/'));
                Some(OrganizationPictureUrl::new(url))
            }
            None => None,
        };
        Ok(OrganizationReadModel {
            id: self.id,
            status,
            created_at: self.created_at.to_jiff().into(),
            owner: OrganizationOwner::User(self.owner_user_id),
            handle: OrganizationHandle::try_from(self.handle)?,
            display_name: OrganizationDisplayName::try_from(self.display_name)?,
            description: self
                .description
                .map(OrganizationDescription::try_from)
                .transpose()?,
            website_url: self
                .website_url
                .map(OrganizationWebsiteUrl::try_from)
                .transpose()?,
            picture,
        })
    }
}

impl PgWindowRow for PgOrganizationRow {
    type SortKey = OrganizationListSortKey;
    type Cursor = OrganizationListCursor;

    fn order_by(key: Self::SortKey, direction: ReadModelWindowSortDirection) -> &'static str {
        match (key, direction) {
            (OrganizationListSortKey::Id, ReadModelWindowSortDirection::Asc) => " ORDER BY id ASC",
            (OrganizationListSortKey::Id, ReadModelWindowSortDirection::Desc) => {
                " ORDER BY id DESC"
            }
            (OrganizationListSortKey::CreatedAt, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY created_at ASC, id ASC"
            }
            (OrganizationListSortKey::CreatedAt, ReadModelWindowSortDirection::Desc) => {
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
            OrganizationListCursor::Id {
                organization_id, ..
            } => {
                query
                    .push("id")
                    .push(operator)
                    .push_bind(organization_id.value());
            }
            OrganizationListCursor::CreatedAt {
                created_at,
                organization_id,
                ..
            } => {
                query
                    .push("(created_at, id)")
                    .push(operator)
                    .push("(")
                    .push_bind(created_at.value().to_sqlx())
                    .push(", ")
                    .push_bind(organization_id.value())
                    .push(")");
            }
        }
    }

    fn cmp_cursor(&self, cursor: Self::Cursor) -> Ordering {
        match cursor {
            OrganizationListCursor::Id {
                organization_id, ..
            } => self.id.cmp(&organization_id),
            OrganizationListCursor::CreatedAt {
                created_at,
                organization_id,
                ..
            } => (self.created_at.to_jiff(), self.id).cmp(&(created_at.value(), organization_id)),
        }
    }
}
