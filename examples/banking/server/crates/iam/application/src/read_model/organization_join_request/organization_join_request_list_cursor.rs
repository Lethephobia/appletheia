use appletheia::application::read_model::{
    ReadModelWindowCursor, ReadModelWindowSort, ReadModelWindowSortDirection,
};
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::OrganizationJoinRequestId;
use serde::{Deserialize, Serialize};

use super::OrganizationJoinRequestListSortKey;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum OrganizationJoinRequestListCursor {
    Id {
        organization_join_request_id: OrganizationJoinRequestId,
        direction: ReadModelWindowSortDirection,
    },
    CreatedAt {
        created_at: EventOccurredAt,
        organization_join_request_id: OrganizationJoinRequestId,
        direction: ReadModelWindowSortDirection,
    },
}

impl ReadModelWindowCursor for OrganizationJoinRequestListCursor {
    type SortKey = OrganizationJoinRequestListSortKey;

    fn sort(&self) -> ReadModelWindowSort<Self::SortKey> {
        match self {
            Self::Id { direction, .. } => ReadModelWindowSort {
                key: OrganizationJoinRequestListSortKey::Id,
                direction: *direction,
            },
            Self::CreatedAt { direction, .. } => ReadModelWindowSort {
                key: OrganizationJoinRequestListSortKey::CreatedAt,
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
        let organization_join_request_id = OrganizationJoinRequestId::new();
        let direction = ReadModelWindowSortDirection::Desc;
        let cursor = OrganizationJoinRequestListCursor::Id {
            organization_join_request_id,
            direction,
        };
        let encoded = cursor.try_into_resource_window_cursor().unwrap();
        assert_eq!(
            encoded.clone().try_into_json().unwrap(),
            json!({"type": "id", "data": {"organization_join_request_id": organization_join_request_id, "direction": "desc"}})
        );

        let decoded =
            OrganizationJoinRequestListCursor::try_from_resource_window_cursor(encoded).unwrap();
        assert_eq!(decoded, cursor);
        assert_eq!(
            decoded.sort(),
            ReadModelWindowSort {
                key: OrganizationJoinRequestListSortKey::Id,
                direction
            }
        );
    }

    #[test]
    fn created_at_cursor_preserves_its_timestamp_and_id_when_encoded() {
        let organization_join_request_id = OrganizationJoinRequestId::new();
        let created_at = Timestamp::new(0, 123_456_000).unwrap().into();
        let direction = ReadModelWindowSortDirection::Asc;
        let cursor = OrganizationJoinRequestListCursor::CreatedAt {
            created_at,
            organization_join_request_id,
            direction,
        };
        let encoded = cursor.try_into_resource_window_cursor().unwrap();
        assert_eq!(
            encoded.clone().try_into_json().unwrap(),
            json!({"type": "created_at", "data": {
                "created_at": "1970-01-01T00:00:00.123456Z", "organization_join_request_id": organization_join_request_id, "direction": "asc"
            }})
        );
        let decoded =
            OrganizationJoinRequestListCursor::try_from_resource_window_cursor(encoded).unwrap();
        assert_eq!(decoded, cursor);
        assert_eq!(
            decoded.sort(),
            ReadModelWindowSort {
                key: OrganizationJoinRequestListSortKey::CreatedAt,
                direction
            }
        );
    }
}
