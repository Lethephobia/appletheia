use super::OrganizationMembershipListScope;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationMembershipListCriteria {
    pub scope: OrganizationMembershipListScope,
}
