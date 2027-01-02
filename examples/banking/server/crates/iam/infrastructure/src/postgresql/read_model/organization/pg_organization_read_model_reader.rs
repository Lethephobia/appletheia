use appletheia::{
    application::read_model::{ReadModelWindow, ReadModelWindowRequest},
    domain::AggregateId,
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    OrganizationListCriteria, OrganizationListCursor, OrganizationLookupKey, OrganizationReadModel,
    OrganizationReadModelPage, OrganizationReadModelReader, OrganizationReadModelReaderError,
};
use banking_iam_domain::OrganizationId;
use sqlx::{Postgres, QueryBuilder};

use super::super::pg_window_page::PgWindowPage;
use super::{PgOrganizationReadModelReaderConfig, pg_organization_row::PgOrganizationRow};

pub struct PgOrganizationReadModelReader {
    config: PgOrganizationReadModelReaderConfig,
}

impl PgOrganizationReadModelReader {
    pub fn new(config: PgOrganizationReadModelReaderConfig) -> Self {
        Self { config }
    }
}

impl OrganizationReadModelReader for PgOrganizationReadModelReader {
    type Uow = PgUnitOfWork;

    async fn find_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        lookup_key: OrganizationLookupKey,
    ) -> Result<Option<OrganizationReadModel>, OrganizationReadModelReaderError> {
        let mut query = QueryBuilder::<Postgres>::new(
            "SELECT id, status, created_at, owner_user_id, handle, display_name,
                    description, website_url, picture
             FROM organizations
             WHERE status <> 'deleted'",
        );
        match &lookup_key {
            OrganizationLookupKey::Id(id) => query.push(" AND id = ").push_bind(id.value()),
            OrganizationLookupKey::Handle(handle) => {
                query.push(" AND handle = ").push_bind(handle.value())
            }
        };
        let mut rows = query
            .push(" LIMIT 2")
            .build_query_as::<PgOrganizationRow>()
            .fetch_all(&mut **uow.transaction_mut())
            .await
            .map_err(|source| OrganizationReadModelReaderError::Persistence(Box::new(source)))?;
        if rows.len() > 1 {
            return Err(OrganizationReadModelReaderError::AmbiguousHandle);
        }
        let row = rows.pop();
        row.map(|row| row.try_into_read_model(&self.config.picture_base_url))
            .transpose()
            .map_err(|source| OrganizationReadModelReaderError::InvalidData(Box::new(source)))
    }

    async fn find_by_ids_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        ids: &[OrganizationId],
    ) -> Result<Vec<OrganizationReadModel>, OrganizationReadModelReaderError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let values: Vec<_> = ids.iter().map(AggregateId::value).collect();
        let rows = sqlx::query_as::<_, PgOrganizationRow>(
            "SELECT id, status, created_at, owner_user_id, handle, display_name,
                    description, website_url, picture
             FROM organizations
             WHERE status <> 'deleted' AND id = ANY($1)
             ORDER BY array_position($1, id)",
        )
        .bind(&values)
        .fetch_all(&mut **uow.transaction_mut())
        .await
        .map_err(|source| OrganizationReadModelReaderError::Persistence(Box::new(source)))?;
        rows.into_iter()
            .map(|row| row.try_into_read_model(&self.config.picture_base_url))
            .collect::<Result<_, _>>()
            .map_err(|source| OrganizationReadModelReaderError::InvalidData(Box::new(source)))
    }

    async fn list_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        criteria: OrganizationListCriteria,
        window: ReadModelWindowRequest<OrganizationListCursor>,
    ) -> Result<OrganizationReadModelPage, OrganizationReadModelReaderError> {
        let mut query = QueryBuilder::<Postgres>::new(
            "WITH visible_rows AS NOT MATERIALIZED (
                 SELECT id, status, created_at, owner_user_id, handle, display_name,
                        description, website_url, picture
                 FROM organizations
                 WHERE status <> 'deleted'",
        );
        if let Some(handles) = criteria.handles {
            let values: Vec<String> = handles.into_iter().map(String::from).collect();
            query.push(" AND handle = ANY(").push_bind(values).push(")");
        }
        query.push(") ");
        let page = PgWindowPage::<PgOrganizationRow>::fetch(uow, query, window)
            .await
            .map_err(|source| OrganizationReadModelReaderError::Persistence(Box::new(source)))?;
        let organizations = page
            .rows
            .into_iter()
            .map(|row| row.try_into_read_model(&self.config.picture_base_url))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|source| OrganizationReadModelReaderError::InvalidData(Box::new(source)))?;
        let window = page.sort.map(|order| ReadModelWindow {
            start_cursor: organizations
                .first()
                .map(|organization| organization.to_cursor(order)),
            end_cursor: organizations
                .last()
                .map(|organization| organization.to_cursor(order)),
            has_before: page.has_before,
            has_after: page.has_after,
        });
        Ok(OrganizationReadModelPage {
            organizations,
            window,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PgOrganizationProjectionStore, PgUserProjectionStore, PgUserReadModelReader,
        PgUserReadModelReaderConfig,
    };
    use appletheia::application::{
        Retryability,
        aggregate::AggregateRef,
        authorization::{
            AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement,
        },
        query::QueryHandler,
        read_model::{
            ReadModelDocument, ReadModelRef, ReadModelWindowSize, ReadModelWindowSort,
            ReadModelWindowSortDirection,
        },
        request_context::{MessageId, Principal, RequestContext},
        unit_of_work::UnitOfWorkFactory,
    };
    use appletheia::infrastructure::postgresql::PgUnitOfWorkFactory;
    use banking_iam_application::{
        OrganizationInsertion, OrganizationListSortKey, OrganizationMemberRelation,
        OrganizationPrivateQuery, OrganizationPrivateQueryHandler,
        OrganizationPrivateQueryHandlerError, OrganizationProjectionStore,
        OrganizationPublicListQuery, OrganizationPublicListQueryHandler, OrganizationPublicQuery,
        OrganizationPublicQueryHandler, OrganizationPublicQueryHandlerError,
        OrganizationReadModelFilter, UserInsertion, UserProjectionStore, UserReadModel,
    };
    use banking_iam_domain::{
        Organization, OrganizationDisplayName, OrganizationHandle, OrganizationId,
        OrganizationOwner, OrganizationPictureObjectName, OrganizationPictureRef,
        OrganizationPictureUrl, OrganizationStatus, User, UserId, UserStatus,
    };
    use jiff::Timestamp;
    use serde_json::json;
    use sqlx::PgPool;
    use url::Url;
    use uuid::Uuid;

    fn reader() -> PgOrganizationReadModelReader {
        PgOrganizationReadModelReader::new(PgOrganizationReadModelReaderConfig {
            picture_base_url: Url::parse("https://example.com/images/").unwrap(),
        })
    }

    fn context(principal: Principal) -> RequestContext {
        RequestContext::new(Uuid::now_v7().into(), MessageId::new(), principal).unwrap()
    }

    async fn insert_organization(
        uow: &mut PgUnitOfWork,
        id: OrganizationId,
        owner_id: UserId,
        handle: &str,
        timestamp: i64,
    ) {
        PgOrganizationProjectionStore
            .insert_organization(
                uow,
                OrganizationInsertion {
                    id,
                    status: OrganizationStatus::Active,
                    created_at: Timestamp::new(timestamp, 0).unwrap().into(),
                    owner: OrganizationOwner::User(owner_id),
                    handle: OrganizationHandle::try_from(handle).unwrap(),
                    display_name: OrganizationDisplayName::try_from("Acme").unwrap(),
                },
            )
            .await
            .unwrap();
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn public_and_private_queries_limit_owner_visibility(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let id = OrganizationId::new();
        let owner_id = UserId::new();
        insert_organization(&mut uow, id, owner_id, "acme", 1).await;
        let object_name = OrganizationPictureObjectName::new(id);
        let picture_url = format!("https://example.com/images/{object_name}");
        PgOrganizationProjectionStore
            .update_picture(
                &mut uow,
                id,
                &Some(OrganizationPictureRef::object_name(object_name)),
            )
            .await
            .unwrap();

        let public = OrganizationPublicQueryHandler::new(reader());
        let anonymous = context(Principal::Anonymous);
        for lookup_key in [
            OrganizationLookupKey::Id(id),
            OrganizationLookupKey::Handle(OrganizationHandle::try_from("acme").unwrap()),
        ] {
            let query = OrganizationPublicQuery { lookup_key };
            assert_eq!(
                public.authorization_plan(&query).unwrap(),
                AuthorizationPlan::None
            );
            let document = public.handle(&mut uow, &anonymous, query).await.unwrap();
            assert_eq!(
                document.read_model_refs(),
                [ReadModelRef::new::<OrganizationReadModel>(id)]
            );
            let value =
                serde_json::to_value(document.try_into_resource_document().unwrap()).unwrap();
            assert_eq!(value["data"]["attributes"]["picture"], picture_url);
            assert!(value["data"]["attributes"].get("status").is_none());
            assert!(value["data"].get("relationships").is_none());
            assert!(value.get("included").is_none());
        }

        let private = OrganizationPrivateQueryHandler::new(
            reader(),
            PgUserReadModelReader::new(PgUserReadModelReaderConfig {
                picture_base_url: Url::parse("https://example.com/users/").unwrap(),
            }),
        );
        let query = OrganizationPrivateQuery {
            organization_id: id,
        };
        let member =
            RelationshipRequirement::check::<Organization>(id, OrganizationMemberRelation::REF);
        assert_eq!(
            private.authorization_plan(&query).unwrap(),
            AuthorizationPlan::OnlyPrincipals(vec![
                PrincipalRequirement::AuthenticatedWithRelationship(member)
            ])
        );
        let authenticated = context(Principal::Authenticated {
            subject: AggregateRef::from_id::<User>(owner_id),
        });
        let pending = private
            .handle(&mut uow, &authenticated, query.clone())
            .await
            .unwrap();
        assert!(pending.included.is_empty());
        assert_eq!(
            pending.data.unwrap().read_model.owner,
            OrganizationOwner::User(owner_id)
        );

        PgUserProjectionStore
            .insert_user(
                &mut uow,
                UserInsertion {
                    id: owner_id,
                    status: UserStatus::Active,
                    created_at: Timestamp::UNIX_EPOCH.into(),
                },
            )
            .await
            .unwrap();
        let document = private
            .handle(&mut uow, &authenticated, query.clone())
            .await
            .unwrap();
        assert_eq!(
            document.read_model_refs(),
            [
                ReadModelRef::new::<OrganizationReadModel>(id),
                ReadModelRef::new::<UserReadModel>(owner_id)
            ]
        );
        let value = serde_json::to_value(document.try_into_resource_document().unwrap()).unwrap();
        assert_eq!(value["data"]["attributes"]["status"], "active");
        assert_eq!(
            value["data"]["relationships"]["owner"]["data"],
            json!({"type":"user","id":owner_id})
        );
        assert_eq!(value["included"][0]["id"], owner_id.to_string());
        assert!(value["included"][0]["attributes"].get("status").is_none());
        assert!(value["included"][0].get("relationships").is_none());

        PgOrganizationProjectionStore
            .update_status(&mut uow, id, OrganizationStatus::Deleted)
            .await
            .unwrap();
        assert!(matches!(
            private.handle(&mut uow, &authenticated, query).await,
            Err(OrganizationPrivateQueryHandlerError::NotFound)
        ));
        let deleted = OrganizationPublicQuery {
            lookup_key: OrganizationLookupKey::Id(id),
        };
        assert!(matches!(
            public.handle(&mut uow, &anonymous, deleted).await,
            Err(OrganizationPublicQueryHandlerError::NotFound)
        ));
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn handle_lookup_retries_ambiguity_until_the_old_projection_is_deleted(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let old = OrganizationId::new();
        let new = OrganizationId::new();
        let owner_id = UserId::new();
        insert_organization(&mut uow, old, owner_id, "acme", 1).await;
        insert_organization(&mut uow, new, owner_id, "acme", 2).await;
        let lookup_key =
            OrganizationLookupKey::Handle(OrganizationHandle::try_from("acme").unwrap());
        let error = reader()
            .find_excluding_deleted(&mut uow, lookup_key.clone())
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            OrganizationReadModelReaderError::AmbiguousHandle
        ));
        assert!(error.is_retryable());

        PgOrganizationProjectionStore
            .update_status(&mut uow, old, OrganizationStatus::Deleted)
            .await
            .unwrap();
        let picture = OrganizationPictureUrl::try_from("https://cdn.example.com/acme.png").unwrap();
        PgOrganizationProjectionStore
            .update_picture(
                &mut uow,
                new,
                &Some(OrganizationPictureRef::external_url(picture.clone())),
            )
            .await
            .unwrap();
        let organization = reader()
            .find_excluding_deleted(&mut uow, lookup_key)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(organization.id, new);
        assert_eq!(organization.picture, Some(picture));
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn public_list_applies_handles_and_status_before_windowing(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let [a, b, c, d, e] =
            [1, 2, 3, 4, 5].map(|n| OrganizationId::try_from_uuid(Uuid::from_u128(n)).unwrap());
        let owner = UserId::new();
        for (id, handle, timestamp) in [
            (a, "alpha", 2),
            (b, "beta", 2),
            (c, "gamma", 2),
            (d, "delta", 2),
            (e, "epsilon", 1),
        ] {
            insert_organization(&mut uow, id, owner, handle, timestamp).await;
        }
        PgOrganizationProjectionStore
            .update_status(&mut uow, c, OrganizationStatus::Deleted)
            .await
            .unwrap();
        let handler = OrganizationPublicListQueryHandler::new(reader());
        let anonymous = context(Principal::Anonymous);
        let criteria = OrganizationListCriteria {
            handles: Some(
                ["alpha", "gamma", "delta", "epsilon"]
                    .map(|s| OrganizationHandle::try_from(s).unwrap())
                    .to_vec(),
            ),
        };
        let one = ReadModelWindowSize::new(1).unwrap();
        let two = ReadModelWindowSize::new(2).unwrap();
        use ReadModelWindowSortDirection::{Asc, Desc};
        for (key, direction, [first, middle, last]) in [
            (OrganizationListSortKey::Id, Asc, [a, d, e]),
            (OrganizationListSortKey::Id, Desc, [e, d, a]),
            (OrganizationListSortKey::CreatedAt, Asc, [e, a, d]),
            (OrganizationListSortKey::CreatedAt, Desc, [d, a, e]),
        ] {
            let sort = ReadModelWindowSort { key, direction };
            let query = |window| OrganizationPublicListQuery {
                criteria: criteria.clone(),
                window,
            };
            let initial = query(ReadModelWindowRequest::Ordered { sort, limit: two });
            assert_eq!(
                handler.authorization_plan(&initial).unwrap(),
                AuthorizationPlan::None
            );
            let page = handler.handle(&mut uow, &anonymous, initial).await.unwrap();
            assert!(page.included.is_empty());
            assert!(
                page.data
                    .iter()
                    .all(|view| view.filter == OrganizationReadModelFilter::Public)
            );
            let ids = page
                .data
                .iter()
                .map(|view| view.read_model.id)
                .collect::<Vec<_>>();
            assert_eq!(ids, [first, middle]);
            let window = page.meta.unwrap().window.unwrap();
            assert!(!window.has_before && window.has_after);
            let cursor = window.end_cursor.unwrap();
            for (request, expected, before, after) in [
                (
                    ReadModelWindowRequest::After { cursor, limit: one },
                    vec![last],
                    true,
                    false,
                ),
                (
                    ReadModelWindowRequest::Before { cursor, limit: one },
                    vec![first],
                    false,
                    true,
                ),
                (
                    ReadModelWindowRequest::Around {
                        cursor,
                        before_limit: one,
                        after_limit: one,
                    },
                    vec![first, middle, last],
                    false,
                    false,
                ),
            ] {
                let result = handler
                    .handle(&mut uow, &anonymous, query(request))
                    .await
                    .unwrap();
                let ids = result
                    .data
                    .iter()
                    .map(|view| view.read_model.id)
                    .collect::<Vec<_>>();
                assert_eq!(ids, expected);
                let boundaries = result.meta.unwrap().window.unwrap();
                assert_eq!(
                    (boundaries.has_before, boundaries.has_after),
                    (before, after)
                );
            }
        }
        for (handles, expected_len) in [(Some(Vec::new()), 0), (None, 2)] {
            let query = OrganizationPublicListQuery {
                criteria: OrganizationListCriteria { handles },
                window: ReadModelWindowRequest::Unordered { limit: two },
            };
            let page = handler.handle(&mut uow, &anonymous, query).await.unwrap();
            assert_eq!(page.data.len(), expected_len);
            assert!(page.meta.is_none());
        }
    }
}
