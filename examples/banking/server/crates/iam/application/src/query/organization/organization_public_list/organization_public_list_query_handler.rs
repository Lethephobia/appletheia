use appletheia::application::{
    query::QueryHandler,
    read_model::{ReadModelListDocument, ReadModelListDocumentMeta, ReadModelView},
    request_context::RequestContext,
};

use super::{OrganizationPublicListQuery, OrganizationPublicListQueryHandlerError};
use crate::read_model::{
    OrganizationListCursor, OrganizationReadModel, OrganizationReadModelFilter,
    OrganizationReadModelIncluded, OrganizationReadModelReader,
};

pub struct OrganizationPublicListQueryHandler<R>
where
    R: OrganizationReadModelReader,
{
    organization_read_model_reader: R,
}

impl<R> OrganizationPublicListQueryHandler<R>
where
    R: OrganizationReadModelReader,
{
    pub fn new(organization_read_model_reader: R) -> Self {
        Self {
            organization_read_model_reader,
        }
    }
}

impl<R> QueryHandler for OrganizationPublicListQueryHandler<R>
where
    R: OrganizationReadModelReader,
{
    type Query = OrganizationPublicListQuery;
    type Output = ReadModelListDocument<
        OrganizationReadModel,
        OrganizationReadModelIncluded,
        OrganizationListCursor,
    >;
    type Error = OrganizationPublicListQueryHandlerError;
    type Uow = R::Uow;

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        _request_context: &RequestContext,
        query: Self::Query,
    ) -> Result<Self::Output, Self::Error> {
        let page = self
            .organization_read_model_reader
            .list_excluding_deleted(uow, query.criteria, query.window)
            .await?;
        Ok(ReadModelListDocument {
            data: page
                .organizations
                .into_iter()
                .map(|organization| ReadModelView {
                    read_model: organization,
                    filter: OrganizationReadModelFilter::Public,
                })
                .collect(),
            included: Vec::new(),
            meta: page.window.map(|window| ReadModelListDocumentMeta {
                window: Some(window),
            }),
        })
    }
}
