use appletheia::query;
use banking_iam_domain::OrganizationMembershipId;

#[query(name = "organization_membership_private")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationMembershipPrivateQuery {
    pub organization_membership_id: OrganizationMembershipId,
}
