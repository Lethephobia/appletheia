use appletheia::application::read_model::{ReadModel, ReadModelType, ReadModelWindowSort};
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{UserBio, UserDisplayName, UserId, UserPictureUrl, UserStatus, Username};

use crate::read_model::UserIdentityReadModelId;

use super::{
    UserListCursor, UserListSortKey, UserReadModelAttributeKey, UserReadModelAttributeValue,
    UserReadModelFilter, UserReadModelRelationship, UserReadModelRelationshipKey,
};

#[derive(Clone, Debug)]
pub struct UserReadModel {
    pub id: UserId,
    pub status: UserStatus,
    pub created_at: EventOccurredAt,
    pub username: Option<Username>,
    pub display_name: Option<UserDisplayName>,
    pub bio: Option<UserBio>,
    pub picture: Option<UserPictureUrl>,
    pub identities: Vec<UserIdentityReadModelId>,
}

impl UserReadModel {
    pub fn to_cursor(&self, sort: ReadModelWindowSort<UserListSortKey>) -> UserListCursor {
        match sort.key {
            UserListSortKey::Id => UserListCursor::Id {
                user_id: self.id,
                direction: sort.direction,
            },
            UserListSortKey::CreatedAt => UserListCursor::CreatedAt {
                created_at: self.created_at,
                user_id: self.id,
                direction: sort.direction,
            },
        }
    }
}

impl ReadModel for UserReadModel {
    type Id = UserId;
    type AttributeKey = UserReadModelAttributeKey;
    type AttributeValue = UserReadModelAttributeValue;
    type RelationshipKey = UserReadModelRelationshipKey;
    type Relationship = UserReadModelRelationship;
    type Filter = UserReadModelFilter;

    const TYPE: ReadModelType = ReadModelType::new("user");

    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn attribute(&self, key: Self::AttributeKey) -> Self::AttributeValue {
        match key {
            UserReadModelAttributeKey::Status => UserReadModelAttributeValue::Status(self.status),
            UserReadModelAttributeKey::CreatedAt => {
                UserReadModelAttributeValue::CreatedAt(self.created_at)
            }
            UserReadModelAttributeKey::Username => {
                UserReadModelAttributeValue::Username(self.username.clone())
            }
            UserReadModelAttributeKey::DisplayName => {
                UserReadModelAttributeValue::DisplayName(self.display_name.clone())
            }
            UserReadModelAttributeKey::Bio => UserReadModelAttributeValue::Bio(self.bio.clone()),
            UserReadModelAttributeKey::Picture => {
                UserReadModelAttributeValue::Picture(self.picture.clone())
            }
        }
    }

    fn relationship(&self, key: Self::RelationshipKey) -> Self::Relationship {
        match key {
            UserReadModelRelationshipKey::Identities => {
                UserReadModelRelationship::Identities(self.identities.clone())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use appletheia::application::read_model::ReadModelView;
    use banking_iam_domain::{UserBio, UserDisplayName, UserId, UserPictureUrl, Username};
    use jiff::Timestamp;
    use serde_json::json;

    use super::{UserReadModel, UserReadModelFilter, UserStatus};

    #[test]
    fn identities_are_private_and_link_to_the_identity_resource() {
        use crate::read_model::{
            UserIdentityReadModel, UserIdentityReadModelFilter, UserIdentityReadModelId,
        };
        use banking_iam_domain::{UserIdentityProvider, UserIdentitySubject};

        let provider = UserIdentityProvider::try_from("example").unwrap();
        let subject = UserIdentitySubject::try_from("alice").unwrap();
        let user_id = UserId::new();
        let identity_id = UserIdentityReadModelId::new(user_id, &provider, &subject).unwrap();
        let user = UserReadModel {
            id: user_id,
            status: UserStatus::Active,
            created_at: Timestamp::UNIX_EPOCH.into(),
            username: None,
            display_name: None,
            bio: None,
            picture: Some(UserPictureUrl::try_from("https://example.com/alice.png").unwrap()),
            identities: vec![identity_id],
        };
        let public = ReadModelView {
            read_model: user.clone(),
            filter: UserReadModelFilter::Public,
        }
        .try_into_resource()
        .unwrap();
        let private = ReadModelView {
            read_model: user,
            filter: UserReadModelFilter::Private,
        }
        .try_into_resource()
        .unwrap();
        let identity = UserIdentityReadModel {
            id: identity_id,
            user_id,
            provider,
            subject,
            email: None,
        };
        let private_identity = ReadModelView {
            read_model: identity.clone(),
            filter: UserIdentityReadModelFilter::Private,
        }
        .try_into_resource()
        .unwrap();
        let identity_with_user = ReadModelView {
            read_model: identity,
            filter: UserIdentityReadModelFilter::PrivateWithUser,
        }
        .try_into_resource()
        .unwrap();

        let public_json = serde_json::to_value(public).unwrap();
        let private_json = serde_json::to_value(private).unwrap();
        let identity_json = serde_json::to_value(private_identity).unwrap();
        let identity_with_user_json = serde_json::to_value(identity_with_user).unwrap();
        assert!(public_json.get("relationships").is_none());
        assert!(public_json["attributes"].get("status").is_none());
        let mut expected_private_attributes = public_json["attributes"].clone();
        expected_private_attributes["status"] = json!("active");
        assert_eq!(private_json["attributes"], expected_private_attributes);
        assert_eq!(
            public_json["attributes"]["picture"],
            json!("https://example.com/alice.png")
        );
        assert_eq!(
            private_json["relationships"],
            json!({
                "identities": {"data": [{"type": "user_identity", "id": identity_id.to_string()}]}
            })
        );
        assert_eq!(
            identity_json,
            json!({
                "type": "user_identity",
                "id": identity_id.to_string(),
                "attributes": {"provider": "example", "subject": "alice", "email": null}
            })
        );
        assert_eq!(
            identity_with_user_json["attributes"],
            identity_json["attributes"]
        );
        assert_eq!(
            identity_with_user_json["relationships"],
            json!({"user": {"data": {"type": "user", "id": user_id.to_string()}}})
        );
    }

    #[test]
    fn inactive_private_resource_includes_status_and_empty_identity_linkage() {
        let resource = ReadModelView {
            read_model: UserReadModel {
                id: UserId::new(),
                status: UserStatus::Inactive,
                created_at: Timestamp::UNIX_EPOCH.into(),
                username: None,
                display_name: None,
                bio: None,
                picture: None,
                identities: vec![],
            },
            filter: UserReadModelFilter::Private,
        }
        .try_into_resource()
        .unwrap();

        let resource_json = serde_json::to_value(resource).unwrap();
        assert_eq!(resource_json["attributes"]["status"], json!("inactive"));
        assert_eq!(
            resource_json["relationships"],
            json!({"identities": {"data": []}})
        );
    }

    #[test]
    fn public_resource_contains_untagged_profile_attributes() {
        let id = UserId::new();
        let view = ReadModelView {
            read_model: UserReadModel {
                id,
                status: UserStatus::Active,
                created_at: Timestamp::UNIX_EPOCH.into(),
                username: Some(Username::new("alice".to_owned()).unwrap()),
                display_name: Some(UserDisplayName::new("Alice".to_owned()).unwrap()),
                bio: Some(UserBio::new("Hello".to_owned()).unwrap()),
                picture: Some(UserPictureUrl::try_from("https://example.com/alice.png").unwrap()),
                identities: vec![],
            },
            filter: UserReadModelFilter::Public,
        };

        let resource = view.try_into_resource().unwrap();

        assert_eq!(
            serde_json::to_value(resource).unwrap(),
            json!({
                "type": "user",
                "id": id.to_string(),
                "attributes": {
                    "created_at": "1970-01-01T00:00:00Z",
                    "username": "alice",
                    "display_name": "Alice",
                    "bio": "Hello",
                    "picture": "https://example.com/alice.png"
                }
            })
        );
    }

    #[test]
    fn public_resource_preserves_unset_attributes_as_null() {
        let id = UserId::new();
        let view = ReadModelView {
            read_model: UserReadModel {
                id,
                status: UserStatus::Active,
                created_at: Timestamp::UNIX_EPOCH.into(),
                username: None,
                display_name: None,
                bio: None,
                picture: None,
                identities: vec![],
            },
            filter: UserReadModelFilter::Public,
        };

        let resource = view.try_into_resource().unwrap();

        assert_eq!(
            serde_json::to_value(resource).unwrap(),
            json!({
                "type": "user",
                "id": id.to_string(),
                "attributes": {
                    "created_at": "1970-01-01T00:00:00Z",
                    "username": null,
                    "display_name": null,
                    "bio": null,
                    "picture": null
                }
            })
        );
    }
}
