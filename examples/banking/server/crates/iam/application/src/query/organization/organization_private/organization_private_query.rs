use appletheia::query;
use banking_iam_domain::OrganizationId;

#[query(name = "organization_private")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationPrivateQuery {
    pub organization_id: OrganizationId,
}
