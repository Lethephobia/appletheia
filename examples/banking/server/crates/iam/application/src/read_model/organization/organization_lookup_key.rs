use banking_iam_domain::{OrganizationHandle, OrganizationId};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OrganizationLookupKey {
    Id(OrganizationId),
    Handle(OrganizationHandle),
}
