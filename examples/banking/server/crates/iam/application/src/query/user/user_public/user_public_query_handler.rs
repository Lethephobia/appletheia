use appletheia::application::{
    query::QueryHandler,
    read_model::{ReadModelSingleDocument, ReadModelView},
    request_context::RequestContext,
};

use super::{UserPublicQuery, UserPublicQueryHandlerError};
use crate::read_model::{
    UserReadModel, UserReadModelFilter, UserReadModelIncluded, UserReadModelReader,
};

pub struct UserPublicQueryHandler<R>
where
    R: UserReadModelReader,
{
    user_read_model_reader: R,
}

impl<R> UserPublicQueryHandler<R>
where
    R: UserReadModelReader,
{
    pub fn new(user_read_model_reader: R) -> Self {
        Self {
            user_read_model_reader,
        }
    }
}

impl<R> QueryHandler for UserPublicQueryHandler<R>
where
    R: UserReadModelReader,
{
    type Query = UserPublicQuery;
    type Output = ReadModelSingleDocument<UserReadModel, UserReadModelIncluded>;
    type Error = UserPublicQueryHandlerError;
    type Uow = R::Uow;

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        _request_context: &RequestContext,
        query: Self::Query,
    ) -> Result<Self::Output, Self::Error> {
        let user = self
            .user_read_model_reader
            .find_excluding_deleted(uow, query.lookup_key)
            .await?
            .ok_or(UserPublicQueryHandlerError::NotFound)?;

        Ok(ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: user,
                filter: UserReadModelFilter::Public,
            }),
            included: Vec::new(),
        })
    }
}
