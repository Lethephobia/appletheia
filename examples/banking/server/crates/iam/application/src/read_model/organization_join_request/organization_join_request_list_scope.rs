use banking_iam_domain::{OrganizationId, UserId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrganizationJoinRequestListScope {
    Organization(OrganizationId),
    Requester(UserId),
}
