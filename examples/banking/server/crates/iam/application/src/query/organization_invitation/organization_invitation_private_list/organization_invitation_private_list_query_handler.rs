use appletheia::application::{
    authorization::{AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement},
    query::QueryHandler,
    read_model::{ReadModelListDocument, ReadModelListDocumentMeta, ReadModelView},
    request_context::RequestContext,
};
use banking_iam_domain::{Organization, OrganizationInvitationIssuer, User};

use super::{
    OrganizationInvitationPrivateListQuery, OrganizationInvitationPrivateListQueryHandlerError,
};
use crate::authorization::{OrganizationAdminRelation, UserOwnerRelation};
use crate::read_model::{
    OrganizationInvitationListCursor, OrganizationInvitationListScope,
    OrganizationInvitationReadModel, OrganizationInvitationReadModelFilter,
    OrganizationInvitationReadModelIncluded, OrganizationInvitationReadModelReader,
    OrganizationReadModelFilter, OrganizationReadModelReader, UserReadModelFilter,
    UserReadModelReader,
};

pub struct OrganizationInvitationPrivateListQueryHandler<R, O, U>
where
    R: OrganizationInvitationReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    organization_invitation_read_model_reader: R,
    organization_read_model_reader: O,
    user_read_model_reader: U,
}

impl<R, O, U> OrganizationInvitationPrivateListQueryHandler<R, O, U>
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

impl<R, O, U> QueryHandler for OrganizationInvitationPrivateListQueryHandler<R, O, U>
where
    R: OrganizationInvitationReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    type Query = OrganizationInvitationPrivateListQuery;
    type Output = ReadModelListDocument<
        OrganizationInvitationReadModel,
        OrganizationInvitationReadModelIncluded,
        OrganizationInvitationListCursor,
    >;
    type Error = OrganizationInvitationPrivateListQueryHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(&self, query: &Self::Query) -> Result<AuthorizationPlan, Self::Error> {
        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            PrincipalRequirement::AuthenticatedWithRelationship(match query.criteria.scope {
                OrganizationInvitationListScope::Organization(organization_id) => {
                    RelationshipRequirement::check::<Organization>(
                        organization_id,
                        OrganizationAdminRelation::REF,
                    )
                }
                OrganizationInvitationListScope::Invitee(invitee_id) => {
                    RelationshipRequirement::check::<User>(invitee_id, UserOwnerRelation::REF)
                }
            }),
        ]))
    }

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        _request_context: &RequestContext,
        query: Self::Query,
    ) -> Result<Self::Output, Self::Error> {
        let scope = query.criteria.scope;
        let filter = match scope {
            OrganizationInvitationListScope::Organization(_) => {
                OrganizationInvitationReadModelFilter::PrivateWithInviteeAndIssuer
            }
            OrganizationInvitationListScope::Invitee(_) => {
                OrganizationInvitationReadModelFilter::PrivateWithOrganizationAndIssuer
            }
        };
        let page = self
            .organization_invitation_read_model_reader
            .list(uow, query.criteria, query.window)
            .await?;

        let mut organization_ids = Vec::new();
        let mut user_ids = Vec::new();
        for invitation in &page.invitations {
            match scope {
                OrganizationInvitationListScope::Organization(_) => {
                    user_ids.push(invitation.invitee_id);
                }
                OrganizationInvitationListScope::Invitee(_) => {
                    organization_ids.push(invitation.organization_id);
                }
            }
            if let OrganizationInvitationIssuer::User(id) = invitation.issuer {
                user_ids.push(id);
            }
        }
        organization_ids.sort_unstable();
        organization_ids.dedup();
        user_ids.sort_unstable();
        user_ids.dedup();

        let mut included = Vec::new();
        let organizations = self
            .organization_read_model_reader
            .find_by_ids_excluding_deleted(uow, &organization_ids)
            .await?;
        for organization in organizations {
            included.push(OrganizationInvitationReadModelIncluded::Organization(
                ReadModelView {
                    read_model: organization,
                    filter: OrganizationReadModelFilter::Public,
                },
            ));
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

        Ok(ReadModelListDocument {
            data: page
                .invitations
                .into_iter()
                .map(|invitation| ReadModelView {
                    read_model: invitation,
                    filter,
                })
                .collect(),
            included,
            meta: page.window.map(|window| ReadModelListDocumentMeta {
                window: Some(window),
            }),
        })
    }
}
