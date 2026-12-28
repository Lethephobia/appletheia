use banking_iam_domain::OrganizationHandle;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OrganizationListCriteria {
    /// Matches any listed handle. An omitted list matches all handles, an empty list none.
    pub handles: Option<Vec<OrganizationHandle>>,
}
