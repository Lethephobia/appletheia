use appletheia::command;
use banking_iam_domain::{
    OrganizationInvitationExpiresAt, OrganizationInvitationId, OrganizationInvitationIssuer,
};
use serde::{Deserialize, Serialize};

/// Reissues an expired invitation to the same user.
#[command(name = "organization_invitation_reissue")]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrganizationInvitationReissueCommand {
    pub organization_invitation_id: OrganizationInvitationId,
    pub issuer: OrganizationInvitationIssuer,
    pub expires_at: OrganizationInvitationExpiresAt,
}
