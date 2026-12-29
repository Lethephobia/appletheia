use appletheia::application::read_model::{ReadModel, ReadModelType, ReadModelWindowSort};
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationDescription, OrganizationDisplayName, OrganizationHandle, OrganizationId,
    OrganizationOwner, OrganizationPictureUrl, OrganizationStatus, OrganizationWebsiteUrl,
};

use super::{
    OrganizationListCursor, OrganizationListSortKey, OrganizationReadModelAttributeKey,
    OrganizationReadModelAttributeValue, OrganizationReadModelFilter,
    OrganizationReadModelRelationship, OrganizationReadModelRelationshipKey,
};

#[derive(Clone, Debug)]
pub struct OrganizationReadModel {
    pub id: OrganizationId,
    pub status: OrganizationStatus,
    pub created_at: EventOccurredAt,
    pub owner: OrganizationOwner,
    pub handle: OrganizationHandle,
    pub display_name: OrganizationDisplayName,
    pub description: Option<OrganizationDescription>,
    pub website_url: Option<OrganizationWebsiteUrl>,
    pub picture: Option<OrganizationPictureUrl>,
}

impl OrganizationReadModel {
    pub fn to_cursor(
        &self,
        sort: ReadModelWindowSort<OrganizationListSortKey>,
    ) -> OrganizationListCursor {
        match sort.key {
            OrganizationListSortKey::Id => OrganizationListCursor::Id {
                organization_id: self.id,
                direction: sort.direction,
            },
            OrganizationListSortKey::CreatedAt => OrganizationListCursor::CreatedAt {
                created_at: self.created_at,
                organization_id: self.id,
                direction: sort.direction,
            },
        }
    }
}

impl ReadModel for OrganizationReadModel {
    type Id = OrganizationId;
    type AttributeKey = OrganizationReadModelAttributeKey;
    type AttributeValue = OrganizationReadModelAttributeValue;
    type RelationshipKey = OrganizationReadModelRelationshipKey;
    type Relationship = OrganizationReadModelRelationship;
    type Filter = OrganizationReadModelFilter;

    const TYPE: ReadModelType = ReadModelType::new("organization");

    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn attribute(&self, key: Self::AttributeKey) -> Self::AttributeValue {
        match key {
            OrganizationReadModelAttributeKey::Status => {
                OrganizationReadModelAttributeValue::Status(self.status)
            }
            OrganizationReadModelAttributeKey::CreatedAt => {
                OrganizationReadModelAttributeValue::CreatedAt(self.created_at)
            }
            OrganizationReadModelAttributeKey::Handle => {
                OrganizationReadModelAttributeValue::Handle(self.handle.clone())
            }
            OrganizationReadModelAttributeKey::DisplayName => {
                OrganizationReadModelAttributeValue::DisplayName(self.display_name.clone())
            }
            OrganizationReadModelAttributeKey::Description => {
                OrganizationReadModelAttributeValue::Description(self.description.clone())
            }
            OrganizationReadModelAttributeKey::WebsiteUrl => {
                OrganizationReadModelAttributeValue::WebsiteUrl(self.website_url.clone())
            }
            OrganizationReadModelAttributeKey::Picture => {
                OrganizationReadModelAttributeValue::Picture(self.picture.clone())
            }
        }
    }

    fn relationship(&self, key: Self::RelationshipKey) -> Self::Relationship {
        match key {
            OrganizationReadModelRelationshipKey::Owner => {
                OrganizationReadModelRelationship::Owner(self.owner)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use appletheia::application::read_model::{
        ReadModelDocument, ReadModelRef, ReadModelSingleDocument, ReadModelView,
    };
    use banking_iam_domain::{UserId, UserStatus, Username};
    use jiff::Timestamp;
    use serde_json::json;

    use super::*;
    use crate::read_model::{OrganizationReadModelIncluded, UserReadModel, UserReadModelFilter};

    #[test]
    fn public_document_exposes_only_the_organization_profile() {
        let id = OrganizationId::new();
        let document = ReadModelSingleDocument::<_, OrganizationReadModelIncluded> {
            data: Some(ReadModelView {
                read_model: OrganizationReadModel {
                    id,
                    status: OrganizationStatus::Active,
                    created_at: Timestamp::UNIX_EPOCH.into(),
                    owner: OrganizationOwner::User(UserId::new()),
                    handle: OrganizationHandle::try_from("acme-labs").unwrap(),
                    display_name: OrganizationDisplayName::try_from("Acme Labs").unwrap(),
                    description: Some(OrganizationDescription::try_from("Research lab").unwrap()),
                    website_url: Some(
                        OrganizationWebsiteUrl::try_from("https://acme.example.com/").unwrap(),
                    ),
                    picture: Some(
                        OrganizationPictureUrl::try_from("https://example.com/acme.png").unwrap(),
                    ),
                },
                filter: OrganizationReadModelFilter::Public,
            }),
            included: Vec::new(),
        };

        assert_eq!(
            document.read_model_refs(),
            [ReadModelRef::new::<OrganizationReadModel>(id)]
        );
        let resource = document.try_into_resource_document().unwrap();
        assert_eq!(
            serde_json::to_value(resource).unwrap(),
            json!({
                "data": {
                    "type": "organization",
                    "id": id.to_string(),
                    "attributes": {
                        "created_at": "1970-01-01T00:00:00Z",
                        "handle": "acme-labs",
                        "display_name": "Acme Labs",
                        "description": "Research lab",
                        "website_url": "https://acme.example.com/",
                        "picture": "https://example.com/acme.png"
                    }
                }
            })
        );
    }

    #[test]
    fn private_document_links_to_the_included_public_owner() {
        let id = OrganizationId::new();
        let owner_id = UserId::new();
        let document = ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: OrganizationReadModel {
                    id,
                    status: OrganizationStatus::Active,
                    created_at: Timestamp::UNIX_EPOCH.into(),
                    owner: OrganizationOwner::User(owner_id),
                    handle: OrganizationHandle::try_from("acme-labs").unwrap(),
                    display_name: OrganizationDisplayName::try_from("Acme Labs").unwrap(),
                    description: None,
                    website_url: None,
                    picture: None,
                },
                filter: OrganizationReadModelFilter::Private,
            }),
            included: vec![OrganizationReadModelIncluded::Owner(ReadModelView {
                read_model: UserReadModel {
                    id: owner_id,
                    status: UserStatus::Active,
                    created_at: Timestamp::UNIX_EPOCH.into(),
                    username: Some(Username::try_from("alice").unwrap()),
                    display_name: None,
                    bio: None,
                    picture: None,
                    identities: vec![],
                },
                filter: UserReadModelFilter::Public,
            })],
        };

        assert_eq!(
            document.read_model_refs(),
            [
                ReadModelRef::new::<OrganizationReadModel>(id),
                ReadModelRef::new::<UserReadModel>(owner_id),
            ]
        );
        let resource = document.try_into_resource_document().unwrap();
        assert_eq!(
            serde_json::to_value(resource).unwrap(),
            json!({
                "data": {
                    "type": "organization",
                    "id": id.to_string(),
                    "attributes": {
                        "status": "active",
                        "created_at": "1970-01-01T00:00:00Z",
                        "handle": "acme-labs",
                        "display_name": "Acme Labs",
                        "description": null,
                        "website_url": null,
                        "picture": null
                    },
                    "relationships": {
                        "owner": {"data": {"type": "user", "id": owner_id.to_string()}}
                    }
                },
                "included": [{
                    "type": "user",
                    "id": owner_id.to_string(),
                    "attributes": {
                        "created_at": "1970-01-01T00:00:00Z",
                        "username": "alice",
                        "display_name": null,
                        "bio": null,
                        "picture": null
                    }
                }]
            })
        );
    }
}
