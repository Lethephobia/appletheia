use appletheia::application::read_model::{ReadModel, ReadModelType, ReadModelWindowSort};
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationId, OrganizationJoinRequestId, OrganizationJoinRequestStatus, UserId,
};

use super::{
    OrganizationJoinRequestListCursor, OrganizationJoinRequestListSortKey,
    OrganizationJoinRequestReadModelAttributeKey, OrganizationJoinRequestReadModelAttributeValue,
    OrganizationJoinRequestReadModelFilter, OrganizationJoinRequestReadModelRelationship,
    OrganizationJoinRequestReadModelRelationshipKey,
};

#[derive(Clone, Debug)]
pub struct OrganizationJoinRequestReadModel {
    pub id: OrganizationJoinRequestId,
    pub status: OrganizationJoinRequestStatus,
    pub created_at: EventOccurredAt,
    pub resolved_at: Option<EventOccurredAt>,
    pub organization_id: OrganizationId,
    pub requester_id: UserId,
}

impl OrganizationJoinRequestReadModel {
    pub fn to_cursor(
        &self,
        sort: ReadModelWindowSort<OrganizationJoinRequestListSortKey>,
    ) -> OrganizationJoinRequestListCursor {
        match sort.key {
            OrganizationJoinRequestListSortKey::Id => OrganizationJoinRequestListCursor::Id {
                organization_join_request_id: self.id,
                direction: sort.direction,
            },
            OrganizationJoinRequestListSortKey::CreatedAt => {
                OrganizationJoinRequestListCursor::CreatedAt {
                    created_at: self.created_at,
                    organization_join_request_id: self.id,
                    direction: sort.direction,
                }
            }
        }
    }
}

impl ReadModel for OrganizationJoinRequestReadModel {
    type Id = OrganizationJoinRequestId;
    type AttributeKey = OrganizationJoinRequestReadModelAttributeKey;
    type AttributeValue = OrganizationJoinRequestReadModelAttributeValue;
    type RelationshipKey = OrganizationJoinRequestReadModelRelationshipKey;
    type Relationship = OrganizationJoinRequestReadModelRelationship;
    type Filter = OrganizationJoinRequestReadModelFilter;

    const TYPE: ReadModelType = ReadModelType::new("organization_join_request");

    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn attribute(&self, key: Self::AttributeKey) -> Self::AttributeValue {
        match key {
            OrganizationJoinRequestReadModelAttributeKey::Status => {
                OrganizationJoinRequestReadModelAttributeValue::Status(self.status)
            }
            OrganizationJoinRequestReadModelAttributeKey::CreatedAt => {
                OrganizationJoinRequestReadModelAttributeValue::CreatedAt(self.created_at)
            }
            OrganizationJoinRequestReadModelAttributeKey::ResolvedAt => {
                OrganizationJoinRequestReadModelAttributeValue::ResolvedAt(self.resolved_at)
            }
        }
    }

    fn relationship(&self, key: Self::RelationshipKey) -> Self::Relationship {
        match key {
            OrganizationJoinRequestReadModelRelationshipKey::Organization => {
                OrganizationJoinRequestReadModelRelationship::Organization(self.organization_id)
            }
            OrganizationJoinRequestReadModelRelationshipKey::Requester => {
                OrganizationJoinRequestReadModelRelationship::Requester(self.requester_id)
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
    use jiff::{SignedDuration, Timestamp};
    use serde_json::json;

    use super::*;
    use crate::read_model::{
        OrganizationJoinRequestReadModelIncluded, OrganizationReadModel,
        OrganizationReadModelFilter, UserReadModel, UserReadModelFilter,
    };

    #[test]
    fn filters_select_relationships_without_changing_join_request_attributes() {
        let join_request = OrganizationJoinRequestReadModel {
            id: OrganizationJoinRequestId::new(),
            status: OrganizationJoinRequestStatus::Pending,
            created_at: Timestamp::UNIX_EPOCH.into(),
            resolved_at: None,
            organization_id: OrganizationId::new(),
            requester_id: UserId::new(),
        };
        let organization =
            json!({"data": {"type": "organization", "id": join_request.organization_id}});
        let requester = json!({"data": {"type": "user", "id": join_request.requester_id}});

        for (filter, relationships) in [
            (
                OrganizationJoinRequestReadModelFilter::Private,
                json!({"organization": organization, "requester": requester}),
            ),
            (
                OrganizationJoinRequestReadModelFilter::PrivateWithRequester,
                json!({"requester": requester}),
            ),
            (
                OrganizationJoinRequestReadModelFilter::PrivateWithOrganization,
                json!({"organization": organization}),
            ),
        ] {
            let view = ReadModelView {
                read_model: join_request.clone(),
                filter,
            };
            let resource = view.try_into_resource().unwrap();
            assert_eq!(
                serde_json::to_value(resource).unwrap(),
                json!({
                    "type": "organization_join_request",
                    "id": join_request.id,
                    "attributes": {
                        "status": "pending",
                        "created_at": "1970-01-01T00:00:00Z",
                        "resolved_at": null
                    },
                    "relationships": relationships
                })
            );
        }
    }

    #[test]
    fn private_document_tracks_the_join_request_and_both_included_public_resources() {
        let id = OrganizationJoinRequestId::new();
        let organization_id = OrganizationId::new();
        let requester_id = UserId::new();
        let document = ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: OrganizationJoinRequestReadModel {
                    id,
                    status: OrganizationJoinRequestStatus::Approved,
                    created_at: Timestamp::UNIX_EPOCH.into(),
                    resolved_at: Some(
                        (Timestamp::UNIX_EPOCH + SignedDuration::from_hours(1)).into(),
                    ),
                    organization_id,
                    requester_id,
                },
                filter: OrganizationJoinRequestReadModelFilter::Private,
            }),
            included: vec![
                OrganizationJoinRequestReadModelIncluded::Organization(ReadModelView {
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
                OrganizationJoinRequestReadModelIncluded::User(ReadModelView {
                    read_model: UserReadModel {
                        id: requester_id,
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
                ReadModelRef::new::<OrganizationJoinRequestReadModel>(id),
                ReadModelRef::new::<OrganizationReadModel>(organization_id),
                ReadModelRef::new::<UserReadModel>(requester_id),
            ]
        );
        let resource = document.try_into_resource_document().unwrap();
        let value = serde_json::to_value(resource).unwrap();
        assert_eq!(value["data"]["attributes"]["status"], "approved");
        assert_eq!(
            value["data"]["attributes"]["resolved_at"],
            "1970-01-01T01:00:00Z"
        );
        for (index, key) in ["organization", "requester"].into_iter().enumerate() {
            let reference = &value["data"]["relationships"][key]["data"];
            let included = &value["included"][index];
            assert_eq!(included["type"], reference["type"]);
            assert_eq!(included["id"], reference["id"]);
            assert!(included.get("relationships").is_none());
            assert!(included["attributes"].get("status").is_none());
        }
    }
}
