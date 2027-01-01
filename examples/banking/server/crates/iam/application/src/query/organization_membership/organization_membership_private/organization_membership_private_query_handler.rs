use appletheia::application::{
    authorization::{AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement},
    query::QueryHandler,
    read_model::{ReadModelSingleDocument, ReadModelView},
    request_context::RequestContext,
};
use banking_iam_domain::OrganizationMembership;

use super::{OrganizationMembershipPrivateQuery, OrganizationMembershipPrivateQueryHandlerError};
use crate::authorization::{
    OrganizationMembershipManagerRelation, OrganizationMembershipUserRelation,
};
use crate::read_model::{
    OrganizationLookupKey, OrganizationMembershipReadModel, OrganizationMembershipReadModelFilter,
    OrganizationMembershipReadModelIncluded, OrganizationMembershipReadModelReader,
    OrganizationReadModelFilter, OrganizationReadModelReader, UserLookupKey, UserReadModelFilter,
    UserReadModelReader,
};

pub struct OrganizationMembershipPrivateQueryHandler<R, O, U>
where
    R: OrganizationMembershipReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    organization_membership_read_model_reader: R,
    organization_read_model_reader: O,
    user_read_model_reader: U,
}

impl<R, O, U> OrganizationMembershipPrivateQueryHandler<R, O, U>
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

impl<R, O, U> QueryHandler for OrganizationMembershipPrivateQueryHandler<R, O, U>
where
    R: OrganizationMembershipReadModelReader,
    O: OrganizationReadModelReader<Uow = R::Uow>,
    U: UserReadModelReader<Uow = R::Uow>,
{
    type Query = OrganizationMembershipPrivateQuery;
    type Output = ReadModelSingleDocument<
        OrganizationMembershipReadModel,
        OrganizationMembershipReadModelIncluded,
    >;
    type Error = OrganizationMembershipPrivateQueryHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(&self, query: &Self::Query) -> Result<AuthorizationPlan, Self::Error> {
        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            PrincipalRequirement::AuthenticatedWithRelationship(RelationshipRequirement::Any(
                vec![
                    RelationshipRequirement::check::<OrganizationMembership>(
                        query.organization_membership_id,
                        OrganizationMembershipUserRelation::REF,
                    ),
                    RelationshipRequirement::check::<OrganizationMembership>(
                        query.organization_membership_id,
                        OrganizationMembershipManagerRelation::REF,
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
        let membership = self
            .organization_membership_read_model_reader
            .find_excluding_deleted(uow, query.organization_membership_id)
            .await?
            .ok_or(OrganizationMembershipPrivateQueryHandlerError::NotFound)?;

        let mut included = Vec::new();
        if let Some(organization) = self
            .organization_read_model_reader
            .find_excluding_deleted(uow, OrganizationLookupKey::Id(membership.organization_id))
            .await?
        {
            included.push(OrganizationMembershipReadModelIncluded::Organization(
                ReadModelView {
                    read_model: organization,
                    filter: OrganizationReadModelFilter::Public,
                },
            ));
        }
        if let Some(user) = self
            .user_read_model_reader
            .find_excluding_deleted(uow, UserLookupKey::Id(membership.user_id))
            .await?
        {
            included.push(OrganizationMembershipReadModelIncluded::User(
                ReadModelView {
                    read_model: user,
                    filter: UserReadModelFilter::Public,
                },
            ));
        }

        Ok(ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: membership,
                filter: OrganizationMembershipReadModelFilter::Private,
            }),
            included,
        })
    }
}
