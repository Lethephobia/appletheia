use appletheia::application::{
    authorization::{AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement},
    query::QueryHandler,
    read_model::{ReadModelSingleDocument, ReadModelView},
    request_context::RequestContext,
};
use banking_iam_domain::User;

use super::{UserPrivateQuery, UserPrivateQueryHandlerError};
use crate::authorization::UserOwnerRelation;
use crate::read_model::{
    UserIdentityReadModelFilter, UserIdentityReadModelReader, UserLookupKey, UserReadModel,
    UserReadModelFilter, UserReadModelIncluded, UserReadModelReader,
};

pub struct UserPrivateQueryHandler<R, I>
where
    R: UserReadModelReader,
    I: UserIdentityReadModelReader<Uow = R::Uow>,
{
    user_read_model_reader: R,
    user_identity_read_model_reader: I,
}

impl<R, I> UserPrivateQueryHandler<R, I>
where
    R: UserReadModelReader,
    I: UserIdentityReadModelReader<Uow = R::Uow>,
{
    pub fn new(user_read_model_reader: R, user_identity_read_model_reader: I) -> Self {
        Self {
            user_read_model_reader,
            user_identity_read_model_reader,
        }
    }
}

impl<R, I> QueryHandler for UserPrivateQueryHandler<R, I>
where
    R: UserReadModelReader,
    I: UserIdentityReadModelReader<Uow = R::Uow>,
{
    type Query = UserPrivateQuery;
    type Output = ReadModelSingleDocument<UserReadModel, UserReadModelIncluded>;
    type Error = UserPrivateQueryHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(&self, query: &Self::Query) -> Result<AuthorizationPlan, Self::Error> {
        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            PrincipalRequirement::AuthenticatedWithRelationship(RelationshipRequirement::check::<
                User,
            >(
                query.user_id,
                UserOwnerRelation::REF,
            )),
        ]))
    }

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        _request_context: &RequestContext,
        query: Self::Query,
    ) -> Result<Self::Output, Self::Error> {
        let user = self
            .user_read_model_reader
            .find_excluding_deleted(uow, UserLookupKey::Id(query.user_id))
            .await?
            .ok_or(UserPrivateQueryHandlerError::NotFound)?;

        let included = self
            .user_identity_read_model_reader
            .find_by_ids(uow, &user.identities)
            .await?
            .into_iter()
            .map(|identity| {
                UserReadModelIncluded::Identity(ReadModelView {
                    read_model: identity,
                    filter: UserIdentityReadModelFilter::Private,
                })
            })
            .collect();

        Ok(ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: user,
                filter: UserReadModelFilter::Private,
            }),
            included,
        })
    }
}
