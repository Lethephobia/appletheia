use appletheia::application::{
    query::QueryHandler,
    read_model::{ReadModelSingleDocument, ReadModelView},
    request_context::RequestContext,
};

use super::{OrganizationPublicQuery, OrganizationPublicQueryHandlerError};
use crate::read_model::{
    OrganizationReadModel, OrganizationReadModelFilter, OrganizationReadModelIncluded,
    OrganizationReadModelReader,
};

pub struct OrganizationPublicQueryHandler<R>
where
    R: OrganizationReadModelReader,
{
    organization_read_model_reader: R,
}

impl<R> OrganizationPublicQueryHandler<R>
where
    R: OrganizationReadModelReader,
{
    pub fn new(organization_read_model_reader: R) -> Self {
        Self {
            organization_read_model_reader,
        }
    }
}

impl<R> QueryHandler for OrganizationPublicQueryHandler<R>
where
    R: OrganizationReadModelReader,
{
    type Query = OrganizationPublicQuery;
    type Output = ReadModelSingleDocument<OrganizationReadModel, OrganizationReadModelIncluded>;
    type Error = OrganizationPublicQueryHandlerError;
    type Uow = R::Uow;

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        _request_context: &RequestContext,
        query: Self::Query,
    ) -> Result<Self::Output, Self::Error> {
        let organization = self
            .organization_read_model_reader
            .find_excluding_deleted(uow, query.lookup_key)
            .await?
            .ok_or(OrganizationPublicQueryHandlerError::NotFound)?;

        Ok(ReadModelSingleDocument {
            data: Some(ReadModelView {
                read_model: organization,
                filter: OrganizationReadModelFilter::Public,
            }),
            included: Vec::new(),
        })
    }
}
