use appletheia::application::{
    query::QueryHandler,
    read_model::{ReadModelListDocument, ReadModelListDocumentMeta, ReadModelView},
    request_context::RequestContext,
};

use super::{UserPublicListQuery, UserPublicListQueryHandlerError};
use crate::read_model::{
    UserListCursor, UserReadModel, UserReadModelFilter, UserReadModelIncluded, UserReadModelReader,
};

pub struct UserPublicListQueryHandler<R>
where
    R: UserReadModelReader,
{
    user_read_model_reader: R,
}

impl<R> UserPublicListQueryHandler<R>
where
    R: UserReadModelReader,
{
    pub fn new(user_read_model_reader: R) -> Self {
        Self {
            user_read_model_reader,
        }
    }
}

impl<R> QueryHandler for UserPublicListQueryHandler<R>
where
    R: UserReadModelReader,
{
    type Query = UserPublicListQuery;
    type Output = ReadModelListDocument<UserReadModel, UserReadModelIncluded, UserListCursor>;
    type Error = UserPublicListQueryHandlerError;
    type Uow = R::Uow;

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        _request_context: &RequestContext,
        query: Self::Query,
    ) -> Result<Self::Output, Self::Error> {
        let page = self
            .user_read_model_reader
            .list_excluding_deleted(uow, query.criteria, query.window)
            .await?;
        Ok(ReadModelListDocument {
            data: page
                .users
                .into_iter()
                .map(|user| ReadModelView {
                    read_model: user,
                    filter: UserReadModelFilter::Public,
                })
                .collect(),
            included: Vec::new(),
            meta: page.window.map(|window| ReadModelListDocumentMeta {
                window: Some(window),
            }),
        })
    }
}
