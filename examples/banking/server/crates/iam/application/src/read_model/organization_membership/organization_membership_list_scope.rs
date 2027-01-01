use banking_iam_domain::{OrganizationId, UserId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrganizationMembershipListScope {
    Organization(OrganizationId),
    User(UserId),
}
