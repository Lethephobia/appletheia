use appletheia::application::read_model::{ReadModel, ReadModelType, ReadModelWindowSort};
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationId, OrganizationMembershipId, OrganizationMembershipStatus, UserId,
};

use super::{
    OrganizationMembershipListCursor, OrganizationMembershipListSortKey,
    OrganizationMembershipReadModelAttributeKey, OrganizationMembershipReadModelAttributeValue,
    OrganizationMembershipReadModelFilter, OrganizationMembershipReadModelRelationship,
    OrganizationMembershipReadModelRelationshipKey,
};

#[derive(Clone, Debug)]
pub struct OrganizationMembershipReadModel {
    pub id: OrganizationMembershipId,
    pub status: OrganizationMembershipStatus,
    pub created_at: EventOccurredAt,
    pub organization_id: OrganizationId,
    pub user_id: UserId,
}

impl OrganizationMembershipReadModel {
    pub fn to_cursor(
        &self,
        sort: ReadModelWindowSort<OrganizationMembershipListSortKey>,
    ) -> OrganizationMembershipListCursor {
        match sort.key {
            OrganizationMembershipListSortKey::Id => OrganizationMembershipListCursor::Id {
                organization_membership_id: self.id,
                direction: sort.direction,
            },
            OrganizationMembershipListSortKey::CreatedAt => {
                OrganizationMembershipListCursor::CreatedAt {
                    created_at: self.created_at,
                    organization_membership_id: self.id,
                    direction: sort.direction,
                }
            }
        }
    }
}

impl ReadModel for OrganizationMembershipReadModel {
    type Id = OrganizationMembershipId;
    type AttributeKey = OrganizationMembershipReadModelAttributeKey;
    type AttributeValue = OrganizationMembershipReadModelAttributeValue;
    type RelationshipKey = OrganizationMembershipReadModelRelationshipKey;
    type Relationship = OrganizationMembershipReadModelRelationship;
    type Filter = OrganizationMembershipReadModelFilter;

    const TYPE: ReadModelType = ReadModelType::new("organization_membership");

    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn attribute(&self, key: Self::AttributeKey) -> Self::AttributeValue {
        match key {
            OrganizationMembershipReadModelAttributeKey::Status => {
                OrganizationMembershipReadModelAttributeValue::Status(self.status)
            }
            OrganizationMembershipReadModelAttributeKey::CreatedAt => {
                OrganizationMembershipReadModelAttributeValue::CreatedAt(self.created_at)
            }
        }
    }

    fn relationship(&self, key: Self::RelationshipKey) -> Self::Relationship {
        match key {
            OrganizationMembershipReadModelRelationshipKey::Organization => {
                OrganizationMembershipReadModelRelationship::Organization(self.organization_id)
            }
            OrganizationMembershipReadModelRelationshipKey::User => {
                OrganizationMembershipReadModelRelationship::User(self.user_id)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use appletheia::application::read_model::{
        ReadModelDocument, ReadModelRef, ReadModelSingleDocument, ReadModelView,
    };
    use banking_iam_domain::{
        OrganizationDisplayName, OrganizationHandle, OrganizationOwner, OrganizationStatus,
        UserStatus,
    };
    use jiff::Timestamp;
    use serde_json::json;

    use super::*;
    use crate::read_model::{
        OrganizationMembershipReadModelIncluded, OrganizationReadModel,
        OrganizationReadModelFilter, UserReadModel, UserReadModelFilter,
    };

    #[test]
    fn filters_select_relationships_without_changing_membership_attributes() {
        let membership = OrganizationMembershipReadModel {
            id: OrganizationMembershipId::new(),
            status: OrganizationMembershipStatus::Active,
            created_at: Timestamp::UNIX_EPOCH.into(),
            organization_id: OrganizationId::new(),
            user_id: UserId::new(),
        };
        let organization =
            json!({"data": {"type": "organization", "id": membership.organization_id}});
        let user = json!({"data": {"type": "user", "id": membership.user_id}});

        for (filter, relationships) in [
            (
                OrganizationMembershipReadModelFilter::Private,
                json!({"organization": organization, "user": user}),
            ),
            (
                OrganizationMembershipReadModelFilter::PrivateWithUser,
                json!({"user": user}),
            ),
            (
                OrganizationMembershipReadModelFilter::PrivateWithOrganization,
                json!({"organization": organization}),
            ),
        ] {
            let view = ReadModelView {
                read_model: membership.clone(),
                filter,
            };
            let resource = view.try_into_resource().unwrap();
            assert_eq!(
                serde_json::to_value(resource).unwrap(),
                json!({
                    "type": "organization_membership",
                    "id": membership.id,
                    "attributes": {
                        "status": "active",
                        "created_at": "1970-01-01T00:00:00Z"
                    },
                    "relationships": relationships
                })
            );
        }
    }

    #[test]
    fn private_document_tracks_the_membership_and_both_included_public_resources() {
        let id = OrganizationMembershipId::new();
        let organization_id = OrganizationId::new();
        let user_id = UserId::new();
        let document = ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: OrganizationMembershipReadModel {
                    id,
                    status: OrganizationMembershipStatus::Active,
                    created_at: Timestamp::UNIX_EPOCH.into(),
                    organization_id,
                    user_id,
                },
                filter: OrganizationMembershipReadModelFilter::Private,
            }),
            included: vec![
                OrganizationMembershipReadModelIncluded::Organization(ReadModelView {
                    read_model: OrganizationReadModel {
                        id: organization_id,
                        status: OrganizationStatus::Active,
                        created_at: Timestamp::UNIX_EPOCH.into(),
                        owner: OrganizationOwner::User(UserId::new()),
                        handle: OrganizationHandle::try_from("acme").unwrap(),
                        display_name: OrganizationDisplayName::try_from("Acme").unwrap(),
                        description: None,
                        website_url: None,
                        picture: None,
                    },
                    filter: OrganizationReadModelFilter::Public,
                }),
                OrganizationMembershipReadModelIncluded::User(ReadModelView {
                    read_model: UserReadModel {
                        id: user_id,
                        status: UserStatus::Active,
                        created_at: Timestamp::UNIX_EPOCH.into(),
                        username: None,
                        display_name: None,
                        bio: None,
                        picture: None,
                        identities: Vec::new(),
                    },
                    filter: UserReadModelFilter::Public,
                }),
            ],
        };

        assert_eq!(
            document.read_model_refs(),
            [
                ReadModelRef::new::<OrganizationMembershipReadModel>(id),
                ReadModelRef::new::<OrganizationReadModel>(organization_id),
                ReadModelRef::new::<UserReadModel>(user_id),
            ]
        );
        let resource = document.try_into_resource_document().unwrap();
        let value = serde_json::to_value(resource).unwrap();
        for (index, key) in ["organization", "user"].into_iter().enumerate() {
            let reference = &value["data"]["relationships"][key]["data"];
            let included = &value["included"][index];
            assert_eq!(included["type"], reference["type"]);
            assert_eq!(included["id"], reference["id"]);
            assert!(included.get("relationships").is_none());
            assert!(included["attributes"].get("status").is_none());
        }
    }
}
