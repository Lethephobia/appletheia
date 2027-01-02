use std::cmp::Ordering;

use appletheia::{application::read_model::ReadModelWindowSortDirection, domain::AggregateId};
use banking_iam_application::{
    OrganizationJoinRequestListCursor, OrganizationJoinRequestListSortKey,
    OrganizationJoinRequestReadModel,
};
use banking_iam_domain::{
    OrganizationId, OrganizationJoinRequestId, OrganizationJoinRequestStatus, UserId,
};
use jiff_sqlx::{Timestamp, ToSqlx};
use sqlx::{FromRow, Postgres, QueryBuilder};
use uuid::Uuid;

use super::super::pg_window_row::PgWindowRow;
use super::pg_organization_join_request_row_error::PgOrganizationJoinRequestRowError;

#[derive(FromRow)]
pub(super) struct PgOrganizationJoinRequestRow {
    #[sqlx(try_from = "Uuid")]
    id: OrganizationJoinRequestId,
    status: String,
    created_at: Timestamp,
    resolved_at: Option<Timestamp>,
    #[sqlx(try_from = "Uuid")]
    organization_id: OrganizationId,
    #[sqlx(try_from = "Uuid")]
    requester_id: UserId,
}

impl TryFrom<PgOrganizationJoinRequestRow> for OrganizationJoinRequestReadModel {
    type Error = PgOrganizationJoinRequestRowError;

    fn try_from(row: PgOrganizationJoinRequestRow) -> Result<Self, Self::Error> {
        let status = match row.status.as_str() {
            "pending" => OrganizationJoinRequestStatus::Pending,
            "approved" => OrganizationJoinRequestStatus::Approved,
            "rejected" => OrganizationJoinRequestStatus::Rejected,
            "canceled" => OrganizationJoinRequestStatus::Canceled,
            _ => return Err(PgOrganizationJoinRequestRowError::UnknownStatus(row.status)),
        };
        Ok(Self {
            id: row.id,
            status,
            created_at: row.created_at.to_jiff().into(),
            resolved_at: row.resolved_at.map(|at| at.to_jiff().into()),
            organization_id: row.organization_id,
            requester_id: row.requester_id,
        })
    }
}

impl PgWindowRow for PgOrganizationJoinRequestRow {
    type SortKey = OrganizationJoinRequestListSortKey;
    type Cursor = OrganizationJoinRequestListCursor;

    fn order_by(key: Self::SortKey, direction: ReadModelWindowSortDirection) -> &'static str {
        match (key, direction) {
            (OrganizationJoinRequestListSortKey::Id, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY id ASC"
            }
            (OrganizationJoinRequestListSortKey::Id, ReadModelWindowSortDirection::Desc) => {
                " ORDER BY id DESC"
            }
            (OrganizationJoinRequestListSortKey::CreatedAt, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY created_at ASC, id ASC"
            }
            (OrganizationJoinRequestListSortKey::CreatedAt, ReadModelWindowSortDirection::Desc) => {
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
            OrganizationJoinRequestListCursor::Id {
                organization_join_request_id,
                ..
            } => {
                query
                    .push("id")
                    .push(operator)
                    .push_bind(organization_join_request_id.value());
            }
            OrganizationJoinRequestListCursor::CreatedAt {
                created_at,
                organization_join_request_id,
                ..
            } => {
                query
                    .push("(created_at, id)")
                    .push(operator)
                    .push("(")
                    .push_bind(created_at.value().to_sqlx())
                    .push(", ")
                    .push_bind(organization_join_request_id.value())
                    .push(")");
            }
        }
    }

    fn cmp_cursor(&self, cursor: Self::Cursor) -> Ordering {
        match cursor {
            OrganizationJoinRequestListCursor::Id {
                organization_join_request_id,
                ..
            } => self.id.cmp(&organization_join_request_id),
            OrganizationJoinRequestListCursor::CreatedAt {
                created_at,
                organization_join_request_id,
                ..
            } => (self.created_at.to_jiff(), self.id)
                .cmp(&(created_at.value(), organization_join_request_id)),
        }
    }
}
