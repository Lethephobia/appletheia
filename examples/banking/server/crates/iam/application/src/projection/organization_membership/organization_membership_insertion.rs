use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationId, OrganizationMembershipId, OrganizationMembershipStatus, UserId,
};

pub struct OrganizationMembershipInsertion {
    pub id: OrganizationMembershipId,
    pub status: OrganizationMembershipStatus,
    pub created_at: EventOccurredAt,
    pub organization_id: OrganizationId,
    pub user_id: UserId,
}
