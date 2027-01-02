use appletheia::application::read_model::{ReadModel, ReadModelType, ReadModelWindowSort};
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationId, OrganizationInvitationExpiresAt, OrganizationInvitationId,
    OrganizationInvitationIssuer, OrganizationInvitationStatus, UserId,
};

use super::{
    OrganizationInvitationListCursor, OrganizationInvitationListSortKey,
    OrganizationInvitationReadModelAttributeKey, OrganizationInvitationReadModelAttributeValue,
    OrganizationInvitationReadModelFilter, OrganizationInvitationReadModelRelationship,
    OrganizationInvitationReadModelRelationshipKey,
};

#[derive(Clone, Debug)]
pub struct OrganizationInvitationReadModel {
    pub id: OrganizationInvitationId,
    pub status: OrganizationInvitationStatus,
    pub created_at: EventOccurredAt,
    pub issued_at: EventOccurredAt,
    pub expires_at: OrganizationInvitationExpiresAt,
    pub resolved_at: Option<EventOccurredAt>,
    pub organization_id: OrganizationId,
    pub invitee_id: UserId,
    pub issuer: OrganizationInvitationIssuer,
}

impl OrganizationInvitationReadModel {
    pub fn to_cursor(
        &self,
        sort: ReadModelWindowSort<OrganizationInvitationListSortKey>,
    ) -> OrganizationInvitationListCursor {
        match sort.key {
            OrganizationInvitationListSortKey::Id => OrganizationInvitationListCursor::Id {
                organization_invitation_id: self.id,
                direction: sort.direction,
            },
            OrganizationInvitationListSortKey::CreatedAt => {
                OrganizationInvitationListCursor::CreatedAt {
                    created_at: self.created_at,
                    organization_invitation_id: self.id,
                    direction: sort.direction,
                }
            }
            OrganizationInvitationListSortKey::IssuedAt => {
                OrganizationInvitationListCursor::IssuedAt {
                    issued_at: self.issued_at,
                    organization_invitation_id: self.id,
                    direction: sort.direction,
                }
            }
            OrganizationInvitationListSortKey::ExpiresAt => {
                OrganizationInvitationListCursor::ExpiresAt {
                    expires_at: self.expires_at,
                    organization_invitation_id: self.id,
                    direction: sort.direction,
                }
            }
        }
    }
}

impl ReadModel for OrganizationInvitationReadModel {
    type Id = OrganizationInvitationId;
    type AttributeKey = OrganizationInvitationReadModelAttributeKey;
    type AttributeValue = OrganizationInvitationReadModelAttributeValue;
    type RelationshipKey = OrganizationInvitationReadModelRelationshipKey;
    type Relationship = OrganizationInvitationReadModelRelationship;
    type Filter = OrganizationInvitationReadModelFilter;

    const TYPE: ReadModelType = ReadModelType::new("organization_invitation");

    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn attribute(&self, key: Self::AttributeKey) -> Self::AttributeValue {
        match key {
            OrganizationInvitationReadModelAttributeKey::Status => {
                OrganizationInvitationReadModelAttributeValue::Status(self.status)
            }
            OrganizationInvitationReadModelAttributeKey::CreatedAt => {
                OrganizationInvitationReadModelAttributeValue::CreatedAt(self.created_at)
            }
            OrganizationInvitationReadModelAttributeKey::IssuedAt => {
                OrganizationInvitationReadModelAttributeValue::IssuedAt(self.issued_at)
            }
            OrganizationInvitationReadModelAttributeKey::ExpiresAt => {
                OrganizationInvitationReadModelAttributeValue::ExpiresAt(self.expires_at)
            }
            OrganizationInvitationReadModelAttributeKey::ResolvedAt => {
                OrganizationInvitationReadModelAttributeValue::ResolvedAt(self.resolved_at)
            }
        }
    }

    fn relationship(&self, key: Self::RelationshipKey) -> Self::Relationship {
        match key {
            OrganizationInvitationReadModelRelationshipKey::Organization => {
                OrganizationInvitationReadModelRelationship::Organization(self.organization_id)
            }
            OrganizationInvitationReadModelRelationshipKey::Invitee => {
                OrganizationInvitationReadModelRelationship::Invitee(self.invitee_id)
            }
            OrganizationInvitationReadModelRelationshipKey::Issuer => {
                OrganizationInvitationReadModelRelationship::Issuer(self.issuer)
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
        OrganizationInvitationReadModelIncluded, OrganizationReadModel,
        OrganizationReadModelFilter, UserReadModel, UserReadModelFilter,
    };

    fn invitation(issuer: OrganizationInvitationIssuer) -> OrganizationInvitationReadModel {
        OrganizationInvitationReadModel {
            id: OrganizationInvitationId::new(),
            status: OrganizationInvitationStatus::Pending,
            created_at: Timestamp::UNIX_EPOCH.into(),
            issued_at: (Timestamp::UNIX_EPOCH + SignedDuration::from_hours(1)).into(),
            expires_at: (Timestamp::UNIX_EPOCH + SignedDuration::from_hours(2)).into(),
            resolved_at: None,
            organization_id: OrganizationId::new(),
            invitee_id: UserId::new(),
            issuer,
        }
    }

    #[test]
    fn filters_select_relationships_and_preserve_the_original_and_latest_issue_times() {
        let issuer_id = UserId::new();
        let invitation = invitation(OrganizationInvitationIssuer::User(issuer_id));
        let organization =
            json!({"data": {"type": "organization", "id": invitation.organization_id}});
        let invitee = json!({"data": {"type": "user", "id": invitation.invitee_id}});
        let issuer = json!({"data": {"type": "user", "id": issuer_id}});

        for (filter, relationships) in [
            (
                OrganizationInvitationReadModelFilter::Private,
                json!({"organization": organization, "invitee": invitee, "issuer": issuer}),
            ),
            (
                OrganizationInvitationReadModelFilter::PrivateWithInviteeAndIssuer,
                json!({"invitee": invitee, "issuer": issuer}),
            ),
            (
                OrganizationInvitationReadModelFilter::PrivateWithOrganizationAndIssuer,
                json!({"organization": organization, "issuer": issuer}),
            ),
        ] {
            let view = ReadModelView {
                read_model: invitation.clone(),
                filter,
            };
            let resource = view.try_into_resource().unwrap();
            assert_eq!(
                serde_json::to_value(resource).unwrap(),
                json!({
                    "type": "organization_invitation",
                    "id": invitation.id,
                    "attributes": {
                        "status": "pending",
                        "created_at": "1970-01-01T00:00:00Z",
                        "issued_at": "1970-01-01T01:00:00Z",
                        "expires_at": "1970-01-01T02:00:00Z",
                        "resolved_at": null
                    },
                    "relationships": relationships
                })
            );
        }
    }

    #[test]
    fn system_issued_invitation_tracks_organization_and_invitee_with_null_issuer() {
        let invitation = invitation(OrganizationInvitationIssuer::System);
        let id = invitation.id;
        let organization_id = invitation.organization_id;
        let invitee_id = invitation.invitee_id;
        let document = ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: invitation,
                filter: OrganizationInvitationReadModelFilter::Private,
            }),
            included: vec![
                OrganizationInvitationReadModelIncluded::Organization(ReadModelView {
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
                OrganizationInvitationReadModelIncluded::User(ReadModelView {
                    read_model: UserReadModel {
                        id: invitee_id,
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
                ReadModelRef::new::<OrganizationInvitationReadModel>(id),
                ReadModelRef::new::<OrganizationReadModel>(organization_id),
                ReadModelRef::new::<UserReadModel>(invitee_id),
            ]
        );
        let resource = document.try_into_resource_document().unwrap();
        let value = serde_json::to_value(resource).unwrap();
        let relationships = &value["data"]["relationships"];
        assert_eq!(relationships["issuer"], json!({"data": null}));
        for (index, key) in ["organization", "invitee"].into_iter().enumerate() {
            let reference = &relationships[key]["data"];
            let included = &value["included"][index];
            assert_eq!(included["type"], reference["type"]);
            assert_eq!(included["id"], reference["id"]);
        }
    }
}
