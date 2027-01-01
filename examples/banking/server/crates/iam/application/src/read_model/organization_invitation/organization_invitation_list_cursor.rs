use appletheia::application::read_model::{
    ReadModelWindowCursor, ReadModelWindowSort, ReadModelWindowSortDirection,
};
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{OrganizationInvitationExpiresAt, OrganizationInvitationId};
use serde::{Deserialize, Serialize};

use super::OrganizationInvitationListSortKey;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum OrganizationInvitationListCursor {
    Id {
        organization_invitation_id: OrganizationInvitationId,
        direction: ReadModelWindowSortDirection,
    },
    CreatedAt {
        created_at: EventOccurredAt,
        organization_invitation_id: OrganizationInvitationId,
        direction: ReadModelWindowSortDirection,
    },
    IssuedAt {
        issued_at: EventOccurredAt,
        organization_invitation_id: OrganizationInvitationId,
        direction: ReadModelWindowSortDirection,
    },
    ExpiresAt {
        expires_at: OrganizationInvitationExpiresAt,
        organization_invitation_id: OrganizationInvitationId,
        direction: ReadModelWindowSortDirection,
    },
}

impl ReadModelWindowCursor for OrganizationInvitationListCursor {
    type SortKey = OrganizationInvitationListSortKey;

    fn sort(&self) -> ReadModelWindowSort<Self::SortKey> {
        match self {
            Self::Id { direction, .. } => ReadModelWindowSort {
                key: OrganizationInvitationListSortKey::Id,
                direction: *direction,
            },
            Self::CreatedAt { direction, .. } => ReadModelWindowSort {
                key: OrganizationInvitationListSortKey::CreatedAt,
                direction: *direction,
            },
            Self::IssuedAt { direction, .. } => ReadModelWindowSort {
                key: OrganizationInvitationListSortKey::IssuedAt,
                direction: *direction,
            },
            Self::ExpiresAt { direction, .. } => ReadModelWindowSort {
                key: OrganizationInvitationListSortKey::ExpiresAt,
                direction: *direction,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use serde_json::json;

    use super::*;

    #[test]
    fn id_cursor_preserves_its_sort_and_boundary_when_encoded() {
        let organization_invitation_id = OrganizationInvitationId::new();
        let direction = ReadModelWindowSortDirection::Desc;
        let cursor = OrganizationInvitationListCursor::Id {
            organization_invitation_id,
            direction,
        };
        let encoded = cursor.try_into_resource_window_cursor().unwrap();
        assert_eq!(
            encoded.clone().try_into_json().unwrap(),
            json!({"type": "id", "data": {"organization_invitation_id": organization_invitation_id, "direction": "desc"}})
        );

        let decoded =
            OrganizationInvitationListCursor::try_from_resource_window_cursor(encoded).unwrap();
        assert_eq!(decoded, cursor);
        assert_eq!(
            decoded.sort(),
            ReadModelWindowSort {
                key: OrganizationInvitationListSortKey::Id,
                direction
            }
        );
    }

    #[test]
    fn timestamp_cursors_preserve_the_sort_key_timestamp_and_id_when_encoded() {
        let organization_invitation_id = OrganizationInvitationId::new();
        let timestamp = Timestamp::new(0, 123_456_000).unwrap();
        let direction = ReadModelWindowSortDirection::Asc;
        for (key, field, cursor) in [
            (
                OrganizationInvitationListSortKey::CreatedAt,
                "created_at",
                OrganizationInvitationListCursor::CreatedAt {
                    created_at: timestamp.into(),
                    organization_invitation_id,
                    direction,
                },
            ),
            (
                OrganizationInvitationListSortKey::IssuedAt,
                "issued_at",
                OrganizationInvitationListCursor::IssuedAt {
                    issued_at: timestamp.into(),
                    organization_invitation_id,
                    direction,
                },
            ),
            (
                OrganizationInvitationListSortKey::ExpiresAt,
                "expires_at",
                OrganizationInvitationListCursor::ExpiresAt {
                    expires_at: timestamp.into(),
                    organization_invitation_id,
                    direction,
                },
            ),
        ] {
            let encoded = cursor.try_into_resource_window_cursor().unwrap();
            assert_eq!(
                encoded.clone().try_into_json().unwrap(),
                json!({"type": field, "data": {
                    (field): "1970-01-01T00:00:00.123456Z",
                    "organization_invitation_id": organization_invitation_id,
                    "direction": "asc"
                }})
            );
            let decoded =
                OrganizationInvitationListCursor::try_from_resource_window_cursor(encoded).unwrap();
            assert_eq!(decoded, cursor);
            assert_eq!(decoded.sort(), ReadModelWindowSort { key, direction });
        }
    }
}
