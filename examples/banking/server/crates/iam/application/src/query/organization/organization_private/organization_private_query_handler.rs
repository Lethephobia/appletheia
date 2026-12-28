use appletheia::application::{
    authorization::{AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement},
    query::QueryHandler,
    read_model::{ReadModelSingleDocument, ReadModelView},
    request_context::RequestContext,
};
use banking_iam_domain::{Organization, OrganizationOwner};

use super::{OrganizationPrivateQuery, OrganizationPrivateQueryHandlerError};
use crate::authorization::OrganizationMemberRelation;
use crate::read_model::{
    OrganizationLookupKey, OrganizationReadModel, OrganizationReadModelFilter,
    OrganizationReadModelIncluded, OrganizationReadModelReader, UserLookupKey, UserReadModelFilter,
    UserReadModelReader,
};

pub struct OrganizationPrivateQueryHandler<R, U>
where
    R: OrganizationReadModelReader,
    U: UserReadModelReader<Uow = R::Uow>,
{
    organization_read_model_reader: R,
    user_read_model_reader: U,
}

impl<R, U> OrganizationPrivateQueryHandler<R, U>
where
    R: OrganizationReadModelReader,
    U: UserReadModelReader<Uow = R::Uow>,
{
    pub fn new(organization_read_model_reader: R, user_read_model_reader: U) -> Self {
        Self {
            organization_read_model_reader,
            user_read_model_reader,
        }
    }
}

impl<R, U> QueryHandler for OrganizationPrivateQueryHandler<R, U>
where
    R: OrganizationReadModelReader,
    U: UserReadModelReader<Uow = R::Uow>,
{
    type Query = OrganizationPrivateQuery;
    type Output = ReadModelSingleDocument<OrganizationReadModel, OrganizationReadModelIncluded>;
    type Error = OrganizationPrivateQueryHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(&self, query: &Self::Query) -> Result<AuthorizationPlan, Self::Error> {
        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            PrincipalRequirement::AuthenticatedWithRelationship(RelationshipRequirement::check::<
                Organization,
            >(
                query.organization_id,
                OrganizationMemberRelation::REF,
            )),
        ]))
    }

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        _request_context: &RequestContext,
        query: Self::Query,
    ) -> Result<Self::Output, Self::Error> {
        let organization = self
            .organization_read_model_reader
            .find_excluding_deleted(uow, OrganizationLookupKey::Id(query.organization_id))
            .await?
            .ok_or(OrganizationPrivateQueryHandlerError::NotFound)?;

        let OrganizationOwner::User(owner_id) = organization.owner;
        let included = self
            .user_read_model_reader
            .find_excluding_deleted(uow, UserLookupKey::Id(owner_id))
            .await?
            .into_iter()
            .map(|owner| {
                OrganizationReadModelIncluded::Owner(ReadModelView {
                    read_model: owner,
                    filter: UserReadModelFilter::Public,
                })
            })
            .collect();

        Ok(ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: organization,
                filter: OrganizationReadModelFilter::Private,
            }),
            included,
        })
    }
}
