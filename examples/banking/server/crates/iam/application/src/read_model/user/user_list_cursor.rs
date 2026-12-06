use appletheia::application::read_model::{
    ReadModelWindowCursor, ReadModelWindowSort, ReadModelWindowSortDirection,
};
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::UserId;
use serde::{Deserialize, Serialize};

use super::UserListSortKey;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum UserListCursor {
    Id {
        user_id: UserId,
        direction: ReadModelWindowSortDirection,
    },
    CreatedAt {
        created_at: EventOccurredAt,
        user_id: UserId,
        direction: ReadModelWindowSortDirection,
    },
}

impl ReadModelWindowCursor for UserListCursor {
    type SortKey = UserListSortKey;

    fn sort(&self) -> ReadModelWindowSort<Self::SortKey> {
        match self {
            Self::Id { direction, .. } => ReadModelWindowSort {
                key: UserListSortKey::Id,
                direction: *direction,
            },
            Self::CreatedAt { direction, .. } => ReadModelWindowSort {
                key: UserListSortKey::CreatedAt,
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
        let user_id = UserId::new();
        let direction = ReadModelWindowSortDirection::Desc;
        let cursor = UserListCursor::Id { user_id, direction };
        let encoded = cursor.try_into_resource_window_cursor().unwrap();
        assert_eq!(
            encoded.clone().try_into_json().unwrap(),
            json!({"type": "id", "data": {"user_id": user_id, "direction": "desc"}})
        );

        let decoded = UserListCursor::try_from_resource_window_cursor(encoded).unwrap();
        assert_eq!(decoded, cursor);
        assert_eq!(
            decoded.sort(),
            ReadModelWindowSort {
                key: UserListSortKey::Id,
                direction
            }
        );
    }

    #[test]
    fn created_at_cursor_preserves_its_timestamp_and_id_when_encoded() {
        let user_id = UserId::new();
        let created_at = DateTime::from_timestamp(0, 123_456_000).unwrap().into();
        let direction = ReadModelWindowSortDirection::Asc;
        let cursor = UserListCursor::CreatedAt {
            created_at,
            user_id,
            direction,
        };
        let encoded = cursor.try_into_resource_window_cursor().unwrap();
        assert_eq!(
            encoded.clone().try_into_json().unwrap(),
            json!({"type": "created_at", "data": {
                "created_at": "1970-01-01T00:00:00.123456Z", "user_id": user_id, "direction": "asc"
            }})
        );
        let decoded = UserListCursor::try_from_resource_window_cursor(encoded).unwrap();
        assert_eq!(decoded, cursor);
        assert_eq!(
            decoded.sort(),
            ReadModelWindowSort {
                key: UserListSortKey::CreatedAt,
                direction
            }
        );
    }
}
