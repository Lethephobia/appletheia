use appletheia::application::{
    authorization::{AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement},
    query::QueryHandler,
    read_model::{ReadModelSingleDocument, ReadModelView},
    request_context::RequestContext,
};
use banking_iam_domain::OrganizationJoinRequest;

use super::{OrganizationJoinRequestPrivateQuery, OrganizationJoinRequestPrivateQueryHandlerError};
use crate::authorization::{
    OrganizationJoinRequestManagerRelation, OrganizationJoinRequestRequesterRelation,
};
use crate::read_model::{
    OrganizationJoinRequestReadModel, OrganizationJoinRequestReadModelFilter,
    OrganizationJoinRequestReadModelIncluded, OrganizationJoinRequestReadModelReader,
    OrganizationLookupKey, OrganizationReadModelFilter, OrganizationReadModelReader, UserLookupKey,
    UserReadModelFilter, UserReadModelReader,
};

pub struct OrganizationJoinRequestPrivateQueryHandler<R, O, U>
where
    R: OrganizationJoinRequestReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    organization_join_request_read_model_reader: R,
    organization_read_model_reader: O,
    user_read_model_reader: U,
}

impl<R, O, U> OrganizationJoinRequestPrivateQueryHandler<R, O, U>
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

impl<R, O, U> QueryHandler for OrganizationJoinRequestPrivateQueryHandler<R, O, U>
where
    R: OrganizationJoinRequestReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    type Query = OrganizationJoinRequestPrivateQuery;
    type Output = ReadModelSingleDocument<
        OrganizationJoinRequestReadModel,
        OrganizationJoinRequestReadModelIncluded,
    >;
    type Error = OrganizationJoinRequestPrivateQueryHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(&self, query: &Self::Query) -> Result<AuthorizationPlan, Self::Error> {
        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            PrincipalRequirement::AuthenticatedWithRelationship(RelationshipRequirement::Any(
                vec![
                    RelationshipRequirement::check::<OrganizationJoinRequest>(
                        query.organization_join_request_id,
                        OrganizationJoinRequestRequesterRelation::REF,
                    ),
                    RelationshipRequirement::check::<OrganizationJoinRequest>(
                        query.organization_join_request_id,
                        OrganizationJoinRequestManagerRelation::REF,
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
        let join_request = self
            .organization_join_request_read_model_reader
            .find(uow, query.organization_join_request_id)
            .await?
            .ok_or(OrganizationJoinRequestPrivateQueryHandlerError::NotFound)?;

        let mut included = Vec::new();
        if let Some(organization) = self
            .organization_read_model_reader
            .find_excluding_deleted(uow, OrganizationLookupKey::Id(join_request.organization_id))
            .await?
        {
            included.push(OrganizationJoinRequestReadModelIncluded::Organization(
                ReadModelView {
                    read_model: organization,
                    filter: OrganizationReadModelFilter::Public,
                },
            ));
        }
        if let Some(user) = self
            .user_read_model_reader
            .find_excluding_deleted(uow, UserLookupKey::Id(join_request.requester_id))
            .await?
        {
            included.push(OrganizationJoinRequestReadModelIncluded::User(
                ReadModelView {
                    read_model: user,
                    filter: UserReadModelFilter::Public,
                },
            ));
        }

        Ok(ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: join_request,
                filter: OrganizationJoinRequestReadModelFilter::Private,
            }),
            included,
        })
    }
}
