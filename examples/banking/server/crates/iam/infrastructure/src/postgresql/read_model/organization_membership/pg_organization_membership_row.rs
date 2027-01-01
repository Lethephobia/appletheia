use std::cmp::Ordering;

use appletheia::{application::read_model::ReadModelWindowSortDirection, domain::AggregateId};
use banking_iam_application::{
    OrganizationMembershipListCursor, OrganizationMembershipListSortKey,
    OrganizationMembershipReadModel,
};
use banking_iam_domain::{
    OrganizationId, OrganizationMembershipId, OrganizationMembershipStatus, UserId,
};
use jiff_sqlx::{Timestamp, ToSqlx};
use sqlx::{FromRow, Postgres, QueryBuilder};
use uuid::Uuid;

use super::super::pg_window_row::PgWindowRow;
use super::pg_organization_membership_row_error::PgOrganizationMembershipRowError;

#[derive(FromRow)]
pub(super) struct PgOrganizationMembershipRow {
    #[sqlx(try_from = "Uuid")]
    id: OrganizationMembershipId,
    status: String,
    created_at: Timestamp,
    #[sqlx(try_from = "Uuid")]
    organization_id: OrganizationId,
    #[sqlx(try_from = "Uuid")]
    user_id: UserId,
}

impl TryFrom<PgOrganizationMembershipRow> for OrganizationMembershipReadModel {
    type Error = PgOrganizationMembershipRowError;

    fn try_from(row: PgOrganizationMembershipRow) -> Result<Self, Self::Error> {
        let status = match row.status.as_str() {
            "active" => OrganizationMembershipStatus::Active,
            "deleted" => OrganizationMembershipStatus::Deleted,
            _ => return Err(PgOrganizationMembershipRowError::UnknownStatus(row.status)),
        };
        Ok(Self {
            id: row.id,
            status,
            created_at: row.created_at.to_jiff().into(),
            organization_id: row.organization_id,
            user_id: row.user_id,
        })
    }
}

impl PgWindowRow for PgOrganizationMembershipRow {
    type SortKey = OrganizationMembershipListSortKey;
    type Cursor = OrganizationMembershipListCursor;

    fn order_by(key: Self::SortKey, direction: ReadModelWindowSortDirection) -> &'static str {
        match (key, direction) {
            (OrganizationMembershipListSortKey::Id, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY id ASC"
            }
            (OrganizationMembershipListSortKey::Id, ReadModelWindowSortDirection::Desc) => {
                " ORDER BY id DESC"
            }
            (OrganizationMembershipListSortKey::CreatedAt, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY created_at ASC, id ASC"
            }
            (OrganizationMembershipListSortKey::CreatedAt, ReadModelWindowSortDirection::Desc) => {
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
            OrganizationMembershipListCursor::Id {
                organization_membership_id,
                ..
            } => {
                query
                    .push("id")
                    .push(operator)
                    .push_bind(organization_membership_id.value());
            }
            OrganizationMembershipListCursor::CreatedAt {
                created_at,
                organization_membership_id,
                ..
            } => {
                query
                    .push("(created_at, id)")
                    .push(operator)
                    .push("(")
                    .push_bind(created_at.value().to_sqlx())
                    .push(", ")
                    .push_bind(organization_membership_id.value())
                    .push(")");
            }
        }
    }

    fn cmp_cursor(&self, cursor: Self::Cursor) -> Ordering {
        match cursor {
            OrganizationMembershipListCursor::Id {
                organization_membership_id,
                ..
            } => self.id.cmp(&organization_membership_id),
            OrganizationMembershipListCursor::CreatedAt {
                created_at,
                organization_membership_id,
                ..
            } => (self.created_at.to_jiff(), self.id)
                .cmp(&(created_at.value(), organization_membership_id)),
        }
    }
}
