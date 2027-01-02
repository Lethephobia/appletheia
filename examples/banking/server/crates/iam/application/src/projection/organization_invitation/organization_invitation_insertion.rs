use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationId, OrganizationInvitationExpiresAt, OrganizationInvitationId,
    OrganizationInvitationIssuer, OrganizationInvitationStatus, UserId,
};

pub struct OrganizationInvitationInsertion {
    pub id: OrganizationInvitationId,
    pub status: OrganizationInvitationStatus,
    pub created_at: EventOccurredAt,
    pub issued_at: EventOccurredAt,
    pub expires_at: OrganizationInvitationExpiresAt,
    pub organization_id: OrganizationId,
    pub invitee_id: UserId,
    pub issuer: OrganizationInvitationIssuer,
}
