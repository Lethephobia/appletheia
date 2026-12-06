use appletheia::application::read_model::{
    ReadModelWindowCursor, ReadModelWindowSort, ReadModelWindowSortDirection,
};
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
}

impl ReadModelWindowCursor for UserListCursor {
    type SortKey = UserListSortKey;

    fn sort(&self) -> ReadModelWindowSort<Self::SortKey> {
        match self {
            Self::Id { direction, .. } => ReadModelWindowSort {
                key: UserListSortKey::Id,
                direction: *direction,
            },
        }
    }
}

#[cfg(test)]
mod tests {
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
}
