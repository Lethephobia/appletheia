use appletheia::application::read_model::ReadModelFieldFilter;

use super::{
    OrganizationMembershipReadModelAttributeKey, OrganizationMembershipReadModelRelationshipKey,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrganizationMembershipReadModelFilter {
    Private,
    PrivateWithUser,
    PrivateWithOrganization,
}

impl ReadModelFieldFilter for OrganizationMembershipReadModelFilter {
    type AttributeKey = OrganizationMembershipReadModelAttributeKey;
    type RelationshipKey = OrganizationMembershipReadModelRelationshipKey;

    fn attribute_keys(&self) -> &[Self::AttributeKey] {
        &[
            OrganizationMembershipReadModelAttributeKey::Status,
            OrganizationMembershipReadModelAttributeKey::CreatedAt,
        ]
    }

    fn relationship_keys(&self) -> &[Self::RelationshipKey] {
        match self {
            Self::Private => &[
                OrganizationMembershipReadModelRelationshipKey::Organization,
                OrganizationMembershipReadModelRelationshipKey::User,
            ],
            Self::PrivateWithUser => &[OrganizationMembershipReadModelRelationshipKey::User],
            Self::PrivateWithOrganization => {
                &[OrganizationMembershipReadModelRelationshipKey::Organization]
            }
        }
    }
}
