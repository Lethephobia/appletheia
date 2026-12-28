use appletheia::application::read_model::ReadModelFieldFilter;

use super::{OrganizationReadModelAttributeKey, OrganizationReadModelRelationshipKey};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrganizationReadModelFilter {
    Public,
    Private,
}

impl ReadModelFieldFilter for OrganizationReadModelFilter {
    type AttributeKey = OrganizationReadModelAttributeKey;
    type RelationshipKey = OrganizationReadModelRelationshipKey;

    fn attribute_keys(&self) -> &[Self::AttributeKey] {
        match self {
            Self::Public => &[
                OrganizationReadModelAttributeKey::CreatedAt,
                OrganizationReadModelAttributeKey::Handle,
                OrganizationReadModelAttributeKey::DisplayName,
                OrganizationReadModelAttributeKey::Description,
                OrganizationReadModelAttributeKey::WebsiteUrl,
                OrganizationReadModelAttributeKey::Picture,
            ],
            Self::Private => &[
                OrganizationReadModelAttributeKey::Status,
                OrganizationReadModelAttributeKey::CreatedAt,
                OrganizationReadModelAttributeKey::Handle,
                OrganizationReadModelAttributeKey::DisplayName,
                OrganizationReadModelAttributeKey::Description,
                OrganizationReadModelAttributeKey::WebsiteUrl,
                OrganizationReadModelAttributeKey::Picture,
            ],
        }
    }

    fn relationship_keys(&self) -> &[Self::RelationshipKey] {
        match self {
            Self::Public => &[],
            Self::Private => &[OrganizationReadModelRelationshipKey::Owner],
        }
    }
}
