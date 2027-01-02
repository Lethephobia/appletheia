use appletheia::application::read_model::ReadModelFieldFilter;

use super::{
    OrganizationJoinRequestReadModelAttributeKey, OrganizationJoinRequestReadModelRelationshipKey,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrganizationJoinRequestReadModelFilter {
    Private,
    PrivateWithRequester,
    PrivateWithOrganization,
}

impl ReadModelFieldFilter for OrganizationJoinRequestReadModelFilter {
    type AttributeKey = OrganizationJoinRequestReadModelAttributeKey;
    type RelationshipKey = OrganizationJoinRequestReadModelRelationshipKey;

    fn attribute_keys(&self) -> &[Self::AttributeKey] {
        &[
            OrganizationJoinRequestReadModelAttributeKey::Status,
            OrganizationJoinRequestReadModelAttributeKey::CreatedAt,
            OrganizationJoinRequestReadModelAttributeKey::ResolvedAt,
        ]
    }

    fn relationship_keys(&self) -> &[Self::RelationshipKey] {
        match self {
            Self::Private => &[
                OrganizationJoinRequestReadModelRelationshipKey::Organization,
                OrganizationJoinRequestReadModelRelationshipKey::Requester,
            ],
            Self::PrivateWithRequester => {
                &[OrganizationJoinRequestReadModelRelationshipKey::Requester]
            }
            Self::PrivateWithOrganization => {
                &[OrganizationJoinRequestReadModelRelationshipKey::Organization]
            }
        }
    }
}
