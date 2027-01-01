use appletheia::application::{
    authorization::{AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement},
    query::QueryHandler,
    read_model::{ReadModelListDocument, ReadModelListDocumentMeta, ReadModelView},
    request_context::RequestContext,
};
use banking_iam_domain::{Organization, User};

use super::{
    OrganizationMembershipPrivateListQuery, OrganizationMembershipPrivateListQueryHandlerError,
};
use crate::authorization::{OrganizationMemberRelation, UserOwnerRelation};
use crate::read_model::{
    OrganizationMembershipListCursor, OrganizationMembershipListScope,
    OrganizationMembershipReadModel, OrganizationMembershipReadModelFilter,
    OrganizationMembershipReadModelIncluded, OrganizationMembershipReadModelReader,
    OrganizationReadModelFilter, OrganizationReadModelReader, UserReadModelFilter,
    UserReadModelReader,
};

pub struct OrganizationMembershipPrivateListQueryHandler<R, O, U>
where
    R: OrganizationMembershipReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    organization_membership_read_model_reader: R,
    organization_read_model_reader: O,
    user_read_model_reader: U,
}

impl<R, O, U> OrganizationMembershipPrivateListQueryHandler<R, O, U>
where
    R: OrganizationMembershipReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    pub fn new(
        organization_membership_read_model_reader: R,
        organization_read_model_reader: O,
        user_read_model_reader: U,
    ) -> Self {
        Self {
            organization_membership_read_model_reader,
            organization_read_model_reader,
            user_read_model_reader,
        }
    }
}

impl<R, O, U> QueryHandler for OrganizationMembershipPrivateListQueryHandler<R, O, U>
where
    R: OrganizationMembershipReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    type Query = OrganizationMembershipPrivateListQuery;
    type Output = ReadModelListDocument<
        OrganizationMembershipReadModel,
        OrganizationMembershipReadModelIncluded,
        OrganizationMembershipListCursor,
    >;
    type Error = OrganizationMembershipPrivateListQueryHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(&self, query: &Self::Query) -> Result<AuthorizationPlan, Self::Error> {
        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            PrincipalRequirement::AuthenticatedWithRelationship(match query.criteria.scope {
                OrganizationMembershipListScope::Organization(organization_id) => {
                    RelationshipRequirement::check::<Organization>(
                        organization_id,
                        OrganizationMemberRelation::REF,
                    )
                }
                OrganizationMembershipListScope::User(user_id) => {
                    RelationshipRequirement::check::<User>(user_id, UserOwnerRelation::REF)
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
        let page = self
            .organization_membership_read_model_reader
            .list_excluding_deleted(uow, query.criteria, query.window)
            .await?;
        let (filter, included) = match scope {
            OrganizationMembershipListScope::Organization(_) => {
                let user_ids: Vec<_> = page
                    .memberships
                    .iter()
                    .map(|membership| membership.user_id)
                    .collect();
                let users = self
                    .user_read_model_reader
                    .find_by_ids_excluding_deleted(uow, &user_ids)
                    .await?;
                let included = users
                    .into_iter()
                    .map(|user| {
                        OrganizationMembershipReadModelIncluded::User(ReadModelView {
                            read_model: user,
                            filter: UserReadModelFilter::Public,
                        })
                    })
                    .collect();
                (
                    OrganizationMembershipReadModelFilter::PrivateWithUser,
                    included,
                )
            }
            OrganizationMembershipListScope::User(_) => {
                let organization_ids: Vec<_> = page
                    .memberships
                    .iter()
                    .map(|membership| membership.organization_id)
                    .collect();
                let organizations = self
                    .organization_read_model_reader
                    .find_by_ids_excluding_deleted(uow, &organization_ids)
                    .await?;
                let included = organizations
                    .into_iter()
                    .map(|organization| {
                        OrganizationMembershipReadModelIncluded::Organization(ReadModelView {
                            read_model: organization,
                            filter: OrganizationReadModelFilter::Public,
                        })
                    })
                    .collect();
                (
                    OrganizationMembershipReadModelFilter::PrivateWithOrganization,
                    included,
                )
            }
        };

        Ok(ReadModelListDocument {
            data: page
                .memberships
                .into_iter()
                .map(|membership| ReadModelView {
                    read_model: membership,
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
