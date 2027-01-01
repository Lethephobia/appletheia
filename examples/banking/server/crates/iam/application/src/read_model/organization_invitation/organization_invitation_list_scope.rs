use banking_iam_domain::{OrganizationId, UserId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrganizationInvitationListScope {
    Organization(OrganizationId),
    Invitee(UserId),
}
