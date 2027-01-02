use appletheia::application::read_model::ReadModelFieldFilter;

use super::{
    OrganizationInvitationReadModelAttributeKey, OrganizationInvitationReadModelRelationshipKey,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrganizationInvitationReadModelFilter {
    Private,
    PrivateWithInviteeAndIssuer,
    PrivateWithOrganizationAndIssuer,
}

impl ReadModelFieldFilter for OrganizationInvitationReadModelFilter {
    type AttributeKey = OrganizationInvitationReadModelAttributeKey;
    type RelationshipKey = OrganizationInvitationReadModelRelationshipKey;

    fn attribute_keys(&self) -> &[Self::AttributeKey] {
        &[
            OrganizationInvitationReadModelAttributeKey::Status,
            OrganizationInvitationReadModelAttributeKey::CreatedAt,
            OrganizationInvitationReadModelAttributeKey::IssuedAt,
            OrganizationInvitationReadModelAttributeKey::ExpiresAt,
            OrganizationInvitationReadModelAttributeKey::ResolvedAt,
        ]
    }

    fn relationship_keys(&self) -> &[Self::RelationshipKey] {
        match self {
            Self::Private => &[
                OrganizationInvitationReadModelRelationshipKey::Organization,
                OrganizationInvitationReadModelRelationshipKey::Invitee,
                OrganizationInvitationReadModelRelationshipKey::Issuer,
            ],
            Self::PrivateWithInviteeAndIssuer => &[
                OrganizationInvitationReadModelRelationshipKey::Invitee,
                OrganizationInvitationReadModelRelationshipKey::Issuer,
            ],
            Self::PrivateWithOrganizationAndIssuer => &[
                OrganizationInvitationReadModelRelationshipKey::Organization,
                OrganizationInvitationReadModelRelationshipKey::Issuer,
            ],
        }
    }
}
