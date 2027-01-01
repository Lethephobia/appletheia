use banking_iam_domain::OrganizationInvitationStatus;

use super::OrganizationInvitationListScope;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationInvitationListCriteria {
    pub scope: OrganizationInvitationListScope,
    /// An omitted list matches all statuses, an empty list none.
    pub statuses: Option<Vec<OrganizationInvitationStatus>>,
}
