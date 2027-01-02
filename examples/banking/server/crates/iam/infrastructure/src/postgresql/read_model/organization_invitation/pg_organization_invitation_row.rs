use std::cmp::Ordering;

use appletheia::{application::read_model::ReadModelWindowSortDirection, domain::AggregateId};
use banking_iam_application::{
    OrganizationInvitationListCursor, OrganizationInvitationListSortKey,
    OrganizationInvitationReadModel,
};
use banking_iam_domain::{
    OrganizationId, OrganizationInvitationId, OrganizationInvitationIssuer,
    OrganizationInvitationStatus, UserId,
};
use jiff_sqlx::{Timestamp, ToSqlx};
use sqlx::{FromRow, Postgres, QueryBuilder};
use uuid::Uuid;

use super::super::pg_window_row::PgWindowRow;
use super::pg_organization_invitation_row_error::PgOrganizationInvitationRowError;

#[derive(FromRow)]
pub(super) struct PgOrganizationInvitationRow {
    #[sqlx(try_from = "Uuid")]
    id: OrganizationInvitationId,
    status: String,
    created_at: Timestamp,
    issued_at: Timestamp,
    expires_at: Timestamp,
    resolved_at: Option<Timestamp>,
    #[sqlx(try_from = "Uuid")]
    organization_id: OrganizationId,
    #[sqlx(try_from = "Uuid")]
    invitee_id: UserId,
    issuer_user_id: Option<Uuid>,
}

impl TryFrom<PgOrganizationInvitationRow> for OrganizationInvitationReadModel {
    type Error = PgOrganizationInvitationRowError;

    fn try_from(row: PgOrganizationInvitationRow) -> Result<Self, Self::Error> {
        let status = match row.status.as_str() {
            "pending" => OrganizationInvitationStatus::Pending,
            "accepted" => OrganizationInvitationStatus::Accepted,
            "declined" => OrganizationInvitationStatus::Declined,
            "canceled" => OrganizationInvitationStatus::Canceled,
            _ => return Err(PgOrganizationInvitationRowError::UnknownStatus(row.status)),
        };
        let issuer = match row.issuer_user_id {
            Some(id) => {
                let Ok(user_id) = UserId::try_from_uuid(id);
                OrganizationInvitationIssuer::User(user_id)
            }
            None => OrganizationInvitationIssuer::System,
        };
        Ok(Self {
            id: row.id,
            status,
            created_at: row.created_at.to_jiff().into(),
            issued_at: row.issued_at.to_jiff().into(),
            expires_at: row.expires_at.to_jiff().into(),
            resolved_at: row.resolved_at.map(|at| at.to_jiff().into()),
            organization_id: row.organization_id,
            invitee_id: row.invitee_id,
            issuer,
        })
    }
}

impl PgWindowRow for PgOrganizationInvitationRow {
    type SortKey = OrganizationInvitationListSortKey;
    type Cursor = OrganizationInvitationListCursor;

    fn order_by(key: Self::SortKey, direction: ReadModelWindowSortDirection) -> &'static str {
        match (key, direction) {
            (OrganizationInvitationListSortKey::Id, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY id ASC"
            }
            (OrganizationInvitationListSortKey::Id, ReadModelWindowSortDirection::Desc) => {
                " ORDER BY id DESC"
            }
            (OrganizationInvitationListSortKey::CreatedAt, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY created_at ASC, id ASC"
            }
            (OrganizationInvitationListSortKey::CreatedAt, ReadModelWindowSortDirection::Desc) => {
                " ORDER BY created_at DESC, id DESC"
            }
            (OrganizationInvitationListSortKey::IssuedAt, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY issued_at ASC, id ASC"
            }
            (OrganizationInvitationListSortKey::IssuedAt, ReadModelWindowSortDirection::Desc) => {
                " ORDER BY issued_at DESC, id DESC"
            }
            (OrganizationInvitationListSortKey::ExpiresAt, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY expires_at ASC, id ASC"
            }
            (OrganizationInvitationListSortKey::ExpiresAt, ReadModelWindowSortDirection::Desc) => {
                " ORDER BY expires_at DESC, id DESC"
            }
        }
    }

    fn push_cursor_condition(
        query: &mut QueryBuilder<Postgres>,
        cursor: Self::Cursor,
        operator: &'static str,
    ) {
        let (columns, timestamp, id) = match cursor {
            OrganizationInvitationListCursor::Id {
                organization_invitation_id,
                ..
            } => {
                query
                    .push("id")
                    .push(operator)
                    .push_bind(organization_invitation_id.value());
                return;
            }
            OrganizationInvitationListCursor::CreatedAt {
                created_at,
                organization_invitation_id,
                ..
            } => (
                "(created_at, id)",
                created_at.value(),
                organization_invitation_id,
            ),
            OrganizationInvitationListCursor::IssuedAt {
                issued_at,
                organization_invitation_id,
                ..
            } => (
                "(issued_at, id)",
                issued_at.value(),
                organization_invitation_id,
            ),
            OrganizationInvitationListCursor::ExpiresAt {
                expires_at,
                organization_invitation_id,
                ..
            } => (
                "(expires_at, id)",
                expires_at.value(),
                organization_invitation_id,
            ),
        };
        query
            .push(columns)
            .push(operator)
            .push("(")
            .push_bind(timestamp.to_sqlx())
            .push(", ")
            .push_bind(id.value())
            .push(")");
    }

    fn cmp_cursor(&self, cursor: Self::Cursor) -> Ordering {
        match cursor {
            OrganizationInvitationListCursor::Id {
                organization_invitation_id,
                ..
            } => self.id.cmp(&organization_invitation_id),
            OrganizationInvitationListCursor::CreatedAt {
                created_at,
                organization_invitation_id,
                ..
            } => (self.created_at.to_jiff(), self.id)
                .cmp(&(created_at.value(), organization_invitation_id)),
            OrganizationInvitationListCursor::IssuedAt {
                issued_at,
                organization_invitation_id,
                ..
            } => (self.issued_at.to_jiff(), self.id)
                .cmp(&(issued_at.value(), organization_invitation_id)),
            OrganizationInvitationListCursor::ExpiresAt {
                expires_at,
                organization_invitation_id,
                ..
            } => (self.expires_at.to_jiff(), self.id)
                .cmp(&(expires_at.value(), organization_invitation_id)),
        }
    }
}
