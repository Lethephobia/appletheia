use appletheia::query;
use banking_iam_domain::OrganizationInvitationId;

#[query(name = "organization_invitation_private")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationInvitationPrivateQuery {
    pub organization_invitation_id: OrganizationInvitationId,
}
