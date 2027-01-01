use appletheia::application::authorization::{
    AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement,
};
use appletheia::application::command::CommandHandler;
use appletheia::application::repository::Repository;
use appletheia::application::request_context::RequestContext;
use appletheia::domain::{AggregateId, UniqueValue};
use banking_iam_domain::{
    Organization, OrganizationInvitation, OrganizationInvitationError,
    OrganizationInvitationIssuer, OrganizationMembership, OrganizationMembershipState, User,
};
use banking_shared_kernel_domain::timestamps::CurrentDateTime;

use crate::authorization::{OrganizationInvitationManagerRelation, UserOwnerRelation};

use super::{
    OrganizationInvitationReissueCommand, OrganizationInvitationReissueCommandHandlerError,
    OrganizationInvitationReissueOutput,
};

pub struct OrganizationInvitationReissueCommandHandler<R>
where
    R: Repository,
{
    repository: R,
}

impl<R> OrganizationInvitationReissueCommandHandler<R>
where
    R: Repository,
{
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R> CommandHandler for OrganizationInvitationReissueCommandHandler<R>
where
    R: Repository,
{
    type Command = OrganizationInvitationReissueCommand;
    type Output = OrganizationInvitationReissueOutput;
    type Error = OrganizationInvitationReissueCommandHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(
        &self,
        command: &Self::Command,
    ) -> Result<AuthorizationPlan, Self::Error> {
        let principal_requirement = match command.issuer {
            OrganizationInvitationIssuer::System => PrincipalRequirement::System,
            OrganizationInvitationIssuer::User(user_id) => {
                PrincipalRequirement::AuthenticatedWithRelationship(RelationshipRequirement::All(
                    vec![
                        RelationshipRequirement::check::<User>(user_id, UserOwnerRelation::REF),
                        RelationshipRequirement::check::<OrganizationInvitation>(
                            command.organization_invitation_id,
                            OrganizationInvitationManagerRelation::REF,
                        ),
                    ],
                ))
            }
        };

        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            principal_requirement,
        ]))
    }

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        request_context: &RequestContext,
        command: &Self::Command,
    ) -> Result<Self::Output, Self::Error> {
        let mut organization_invitation = self
            .repository
            .read::<OrganizationInvitation>(uow, command.organization_invitation_id)
            .await?;
        let organization_id = organization_invitation.organization_id()?;
        let organization = self
            .repository
            .read_shared::<Organization>(uow, organization_id)
            .await?;
        if organization.is_deleted()? {
            return Err(OrganizationInvitationError::OrganizationDeleted.into());
        }

        let membership_unique_value = UniqueValue::from_strings([
            organization_id.value().to_string(),
            organization_invitation.invitee_id()?.value().to_string(),
        ])?;
        if self
            .repository
            .find_shared_by_unique_value::<OrganizationMembership>(
                uow,
                OrganizationMembershipState::ORGANIZATION_USER_KEY,
                &membership_unique_value,
            )
            .await?
            .is_some()
        {
            return Err(OrganizationInvitationError::InviteeAlreadyMember.into());
        }

        organization_invitation.reissue(
            command.issuer,
            command.expires_at,
            CurrentDateTime::new(),
        )?;

        self.repository
            .save(uow, request_context, &mut organization_invitation)
            .await?;

        Ok(OrganizationInvitationReissueOutput {})
    }
}
