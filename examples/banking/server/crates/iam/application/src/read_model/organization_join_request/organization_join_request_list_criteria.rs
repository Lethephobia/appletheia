use banking_iam_domain::OrganizationJoinRequestStatus;

use super::OrganizationJoinRequestListScope;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationJoinRequestListCriteria {
    pub scope: OrganizationJoinRequestListScope,
    /// An omitted list matches all statuses, an empty list none.
    pub statuses: Option<Vec<OrganizationJoinRequestStatus>>,
}
