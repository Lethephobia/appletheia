use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationDisplayName, OrganizationHandle, OrganizationId, OrganizationOwner,
    OrganizationStatus,
};

pub struct OrganizationInsertion {
    pub id: OrganizationId,
    pub status: OrganizationStatus,
    pub created_at: EventOccurredAt,
    pub owner: OrganizationOwner,
    pub handle: OrganizationHandle,
    pub display_name: OrganizationDisplayName,
}
