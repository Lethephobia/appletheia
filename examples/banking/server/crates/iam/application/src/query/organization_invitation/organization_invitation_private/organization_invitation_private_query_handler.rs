use appletheia::application::{
    authorization::{AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement},
    query::QueryHandler,
    read_model::{ReadModelSingleDocument, ReadModelView},
    request_context::RequestContext,
};
use banking_iam_domain::{OrganizationInvitation, OrganizationInvitationIssuer};

use super::{OrganizationInvitationPrivateQuery, OrganizationInvitationPrivateQueryHandlerError};
use crate::authorization::{
    OrganizationInvitationInviteeRelation, OrganizationInvitationManagerRelation,
};
use crate::read_model::{
    OrganizationInvitationReadModel, OrganizationInvitationReadModelFilter,
    OrganizationInvitationReadModelIncluded, OrganizationInvitationReadModelReader,
    OrganizationLookupKey, OrganizationReadModelFilter, OrganizationReadModelReader,
    UserReadModelFilter, UserReadModelReader,
};

pub struct OrganizationInvitationPrivateQueryHandler<R, O, U>
where
    R: OrganizationInvitationReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    organization_invitation_read_model_reader: R,
    organization_read_model_reader: O,
    user_read_model_reader: U,
}

impl<R, O, U> OrganizationInvitationPrivateQueryHandler<R, O, U>
where
    R: OrganizationInvitationReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    pub fn new(
        organization_invitation_read_model_reader: R,
        organization_read_model_reader: O,
        user_read_model_reader: U,
    ) -> Self {
        Self {
            organization_invitation_read_model_reader,
            organization_read_model_reader,
            user_read_model_reader,
        }
    }
}

impl<R, O, U> QueryHandler for OrganizationInvitationPrivateQueryHandler<R, O, U>
where
    R: OrganizationInvitationReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    type Query = OrganizationInvitationPrivateQuery;
    type Output = ReadModelSingleDocument<
        OrganizationInvitationReadModel,
        OrganizationInvitationReadModelIncluded,
    >;
    type Error = OrganizationInvitationPrivateQueryHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(&self, query: &Self::Query) -> Result<AuthorizationPlan, Self::Error> {
        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            PrincipalRequirement::AuthenticatedWithRelationship(RelationshipRequirement::Any(
                vec![
                    RelationshipRequirement::check::<OrganizationInvitation>(
                        query.organization_invitation_id,
                        OrganizationInvitationInviteeRelation::REF,
                    ),
                    RelationshipRequirement::check::<OrganizationInvitation>(
                        query.organization_invitation_id,
                        OrganizationInvitationManagerRelation::REF,
                    ),
                ],
            )),
        ]))
    }

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        _request_context: &RequestContext,
        query: Self::Query,
    ) -> Result<Self::Output, Self::Error> {
        let invitation = self
            .organization_invitation_read_model_reader
            .find(uow, query.organization_invitation_id)
            .await?
            .ok_or(OrganizationInvitationPrivateQueryHandlerError::NotFound)?;

        let mut included = Vec::new();
        if let Some(organization) = self
            .organization_read_model_reader
            .find_excluding_deleted(uow, OrganizationLookupKey::Id(invitation.organization_id))
            .await?
        {
            included.push(OrganizationInvitationReadModelIncluded::Organization(
                ReadModelView {
                    read_model: organization,
                    filter: OrganizationReadModelFilter::Public,
                },
            ));
        }
        let mut user_ids = vec![invitation.invitee_id];
        if let OrganizationInvitationIssuer::User(id) = invitation.issuer
            && id != invitation.invitee_id
        {
            user_ids.push(id);
        }
        let users = self
            .user_read_model_reader
            .find_by_ids_excluding_deleted(uow, &user_ids)
            .await?;
        for user in users {
            included.push(OrganizationInvitationReadModelIncluded::User(
                ReadModelView {
                    read_model: user,
                    filter: UserReadModelFilter::Public,
                },
            ));
        }

        Ok(ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: invitation,
                filter: OrganizationInvitationReadModelFilter::Private,
            }),
            included,
        })
    }
}
