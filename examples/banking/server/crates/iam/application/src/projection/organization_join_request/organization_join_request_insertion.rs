use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationId, OrganizationJoinRequestId, OrganizationJoinRequestStatus, UserId,
};

pub struct OrganizationJoinRequestInsertion {
    pub id: OrganizationJoinRequestId,
    pub status: OrganizationJoinRequestStatus,
    pub created_at: EventOccurredAt,
    pub organization_id: OrganizationId,
    pub requester_id: UserId,
}
