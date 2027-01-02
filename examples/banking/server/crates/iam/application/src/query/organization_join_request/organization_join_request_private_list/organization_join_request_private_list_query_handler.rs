use appletheia::application::{
    authorization::{AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement},
    query::QueryHandler,
    read_model::{ReadModelListDocument, ReadModelListDocumentMeta, ReadModelView},
    request_context::RequestContext,
};
use banking_iam_domain::{Organization, User};

use super::{
    OrganizationJoinRequestPrivateListQuery, OrganizationJoinRequestPrivateListQueryHandlerError,
};
use crate::authorization::{OrganizationAdminRelation, UserOwnerRelation};
use crate::read_model::{
    OrganizationJoinRequestListCursor, OrganizationJoinRequestListScope,
    OrganizationJoinRequestReadModel, OrganizationJoinRequestReadModelFilter,
    OrganizationJoinRequestReadModelIncluded, OrganizationJoinRequestReadModelReader,
    OrganizationReadModelFilter, OrganizationReadModelReader, UserReadModelFilter,
    UserReadModelReader,
};

pub struct OrganizationJoinRequestPrivateListQueryHandler<R, O, U>
where
    R: OrganizationJoinRequestReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    organization_join_request_read_model_reader: R,
    organization_read_model_reader: O,
    user_read_model_reader: U,
}

impl<R, O, U> OrganizationJoinRequestPrivateListQueryHandler<R, O, U>
where
    R: OrganizationJoinRequestReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    pub fn new(
        organization_join_request_read_model_reader: R,
        organization_read_model_reader: O,
        user_read_model_reader: U,
    ) -> Self {
        Self {
            organization_join_request_read_model_reader,
            organization_read_model_reader,
            user_read_model_reader,
        }
    }
}

impl<R, O, U> QueryHandler for OrganizationJoinRequestPrivateListQueryHandler<R, O, U>
where
    R: OrganizationJoinRequestReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    type Query = OrganizationJoinRequestPrivateListQuery;
    type Output = ReadModelListDocument<
        OrganizationJoinRequestReadModel,
        OrganizationJoinRequestReadModelIncluded,
        OrganizationJoinRequestListCursor,
    >;
    type Error = OrganizationJoinRequestPrivateListQueryHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(&self, query: &Self::Query) -> Result<AuthorizationPlan, Self::Error> {
        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            PrincipalRequirement::AuthenticatedWithRelationship(match query.criteria.scope {
                OrganizationJoinRequestListScope::Organization(organization_id) => {
                    RelationshipRequirement::check::<Organization>(
                        organization_id,
                        OrganizationAdminRelation::REF,
                    )
                }
                OrganizationJoinRequestListScope::Requester(requester_id) => {
                    RelationshipRequirement::check::<User>(requester_id, UserOwnerRelation::REF)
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
            OrganizationJoinRequestListScope::Organization(_) => {
                OrganizationJoinRequestReadModelFilter::PrivateWithRequester
            }
            OrganizationJoinRequestListScope::Requester(_) => {
                OrganizationJoinRequestReadModelFilter::PrivateWithOrganization
            }
        };
        let page = self
            .organization_join_request_read_model_reader
            .list(uow, query.criteria, query.window)
            .await?;

        let included = match scope {
            OrganizationJoinRequestListScope::Organization(_) => {
                let mut requester_ids: Vec<_> = page
                    .join_requests
                    .iter()
                    .map(|join_request| join_request.requester_id)
                    .collect();
                requester_ids.sort_unstable();
                requester_ids.dedup();
                let users = self
                    .user_read_model_reader
                    .find_by_ids_excluding_deleted(uow, &requester_ids)
                    .await?;
                users
                    .into_iter()
                    .map(|user| {
                        OrganizationJoinRequestReadModelIncluded::User(ReadModelView {
                            read_model: user,
                            filter: UserReadModelFilter::Public,
                        })
                    })
                    .collect()
            }
            OrganizationJoinRequestListScope::Requester(_) => {
                let mut organization_ids: Vec<_> = page
                    .join_requests
                    .iter()
                    .map(|join_request| join_request.organization_id)
                    .collect();
                organization_ids.sort_unstable();
                organization_ids.dedup();
                let organizations = self
                    .organization_read_model_reader
                    .find_by_ids_excluding_deleted(uow, &organization_ids)
                    .await?;
                organizations
                    .into_iter()
                    .map(|organization| {
                        OrganizationJoinRequestReadModelIncluded::Organization(ReadModelView {
                            read_model: organization,
                            filter: OrganizationReadModelFilter::Public,
                        })
                    })
                    .collect()
            }
        };

        Ok(ReadModelListDocument {
            data: page
                .join_requests
                .into_iter()
                .map(|join_request| ReadModelView {
                    read_model: join_request,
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
