use appletheia::application::read_model::{
    ReadModelWindowCursor, ReadModelWindowSort, ReadModelWindowSortDirection,
};
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::OrganizationId;
use serde::{Deserialize, Serialize};

use super::OrganizationListSortKey;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum OrganizationListCursor {
    Id {
        organization_id: OrganizationId,
        direction: ReadModelWindowSortDirection,
    },
    CreatedAt {
        created_at: EventOccurredAt,
        organization_id: OrganizationId,
        direction: ReadModelWindowSortDirection,
    },
}

impl ReadModelWindowCursor for OrganizationListCursor {
    type SortKey = OrganizationListSortKey;

    fn sort(&self) -> ReadModelWindowSort<Self::SortKey> {
        match self {
            Self::Id { direction, .. } => ReadModelWindowSort {
                key: OrganizationListSortKey::Id,
                direction: *direction,
            },
            Self::CreatedAt { direction, .. } => ReadModelWindowSort {
                key: OrganizationListSortKey::CreatedAt,
                direction: *direction,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use serde_json::json;

    use super::*;

    #[test]
    fn id_cursor_preserves_its_sort_and_boundary_when_encoded() {
        let organization_id = OrganizationId::new();
        let direction = ReadModelWindowSortDirection::Desc;
        let cursor = OrganizationListCursor::Id {
            organization_id,
            direction,
        };
        let encoded = cursor.try_into_resource_window_cursor().unwrap();
        assert_eq!(
            encoded.clone().try_into_json().unwrap(),
            json!({"type": "id", "data": {"organization_id": organization_id, "direction": "desc"}})
        );

        let decoded = OrganizationListCursor::try_from_resource_window_cursor(encoded).unwrap();
        assert_eq!(decoded, cursor);
        assert_eq!(
            decoded.sort(),
            ReadModelWindowSort {
                key: OrganizationListSortKey::Id,
                direction
            }
        );
    }

    #[test]
    fn created_at_cursor_preserves_its_timestamp_and_id_when_encoded() {
        let organization_id = OrganizationId::new();
        let created_at = DateTime::from_timestamp(0, 123_456_000).unwrap().into();
        let direction = ReadModelWindowSortDirection::Asc;
        let cursor = OrganizationListCursor::CreatedAt {
            created_at,
            organization_id,
            direction,
        };
        let encoded = cursor.try_into_resource_window_cursor().unwrap();
        assert_eq!(
            encoded.clone().try_into_json().unwrap(),
            json!({"type": "created_at", "data": {
                "created_at": "1970-01-01T00:00:00.123456Z", "organization_id": organization_id, "direction": "asc"
            }})
        );
        let decoded = OrganizationListCursor::try_from_resource_window_cursor(encoded).unwrap();
        assert_eq!(decoded, cursor);
        assert_eq!(
            decoded.sort(),
            ReadModelWindowSort {
                key: OrganizationListSortKey::CreatedAt,
                direction
            }
        );
    }
}
