use appletheia::query;

use crate::read_model::OrganizationLookupKey;

#[query(name = "organization_public")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationPublicQuery {
    pub lookup_key: OrganizationLookupKey,
}
