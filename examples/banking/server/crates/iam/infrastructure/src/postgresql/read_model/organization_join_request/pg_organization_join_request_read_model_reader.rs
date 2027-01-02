use appletheia::{
    application::read_model::{ReadModelWindow, ReadModelWindowRequest},
    domain::AggregateId,
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    OrganizationJoinRequestListCriteria, OrganizationJoinRequestListCursor,
    OrganizationJoinRequestListScope, OrganizationJoinRequestReadModel,
    OrganizationJoinRequestReadModelPage, OrganizationJoinRequestReadModelReader,
    OrganizationJoinRequestReadModelReaderError,
};
use banking_iam_domain::{OrganizationJoinRequestId, OrganizationJoinRequestStatus};
use sqlx::{Postgres, QueryBuilder};

use super::super::pg_window_page::PgWindowPage;
use super::pg_organization_join_request_row::PgOrganizationJoinRequestRow;

pub struct PgOrganizationJoinRequestReadModelReader;

impl OrganizationJoinRequestReadModelReader for PgOrganizationJoinRequestReadModelReader {
    type Uow = PgUnitOfWork;

    async fn find(
        &self,
        uow: &mut Self::Uow,
        organization_join_request_id: OrganizationJoinRequestId,
    ) -> Result<Option<OrganizationJoinRequestReadModel>, OrganizationJoinRequestReadModelReaderError>
    {
        let row = sqlx::query_as::<_, PgOrganizationJoinRequestRow>(
            "SELECT id, status, created_at, resolved_at,
                    organization_id, requester_id
             FROM organization_join_requests
             WHERE id = $1",
        )
        .bind(organization_join_request_id.value())
        .fetch_optional(&mut **uow.transaction_mut())
        .await
        .map_err(|source| {
            OrganizationJoinRequestReadModelReaderError::Persistence(Box::new(source))
        })?;
        row.map(OrganizationJoinRequestReadModel::try_from)
            .transpose()
            .map_err(|source| {
                OrganizationJoinRequestReadModelReaderError::InvalidData(Box::new(source))
            })
    }

    async fn list(
        &self,
        uow: &mut Self::Uow,
        criteria: OrganizationJoinRequestListCriteria,
        window: ReadModelWindowRequest<OrganizationJoinRequestListCursor>,
    ) -> Result<OrganizationJoinRequestReadModelPage, OrganizationJoinRequestReadModelReaderError>
    {
        let mut query = QueryBuilder::<Postgres>::new(
            "WITH visible_rows AS NOT MATERIALIZED (
                 SELECT id, status, created_at, resolved_at,
                        organization_id, requester_id
                 FROM organization_join_requests
                 WHERE ",
        );
        match criteria.scope {
            OrganizationJoinRequestListScope::Organization(id) => {
                query.push("organization_id = ").push_bind(id.value())
            }
            OrganizationJoinRequestListScope::Requester(id) => {
                query.push("requester_id = ").push_bind(id.value())
            }
        };
        if let Some(statuses) = criteria.statuses {
            let values: Vec<_> = statuses
                .into_iter()
                .map(|status| match status {
                    OrganizationJoinRequestStatus::Pending => "pending",
                    OrganizationJoinRequestStatus::Approved => "approved",
                    OrganizationJoinRequestStatus::Rejected => "rejected",
                    OrganizationJoinRequestStatus::Canceled => "canceled",
                })
                .collect();
            query.push(" AND status = ANY(").push_bind(values).push(")");
        }
        query.push(") ");
        let page = PgWindowPage::<PgOrganizationJoinRequestRow>::fetch(uow, query, window)
            .await
            .map_err(|source| {
                OrganizationJoinRequestReadModelReaderError::Persistence(Box::new(source))
            })?;
        let join_requests = page
            .rows
            .into_iter()
            .map(OrganizationJoinRequestReadModel::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|source| {
                OrganizationJoinRequestReadModelReaderError::InvalidData(Box::new(source))
            })?;
        let result_window = page.sort.map(|order| ReadModelWindow {
            start_cursor: join_requests
                .first()
                .map(|join_request| join_request.to_cursor(order)),
            end_cursor: join_requests
                .last()
                .map(|join_request| join_request.to_cursor(order)),
            has_before: page.has_before,
            has_after: page.has_after,
        });
        Ok(OrganizationJoinRequestReadModelPage {
            join_requests,
            window: result_window,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PgOrganizationJoinRequestProjectionStore, PgOrganizationProjectionStore,
        PgOrganizationReadModelReader, PgOrganizationReadModelReaderConfig, PgUserProjectionStore,
        PgUserReadModelReader, PgUserReadModelReaderConfig,
    };
    use appletheia::application::{
        aggregate::AggregateRef,
        authorization::{
            AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement,
        },
        query::QueryHandler,
        read_model::{
            ReadModelDocument, ReadModelRef, ReadModelWindowCursor, ReadModelWindowSize,
            ReadModelWindowSort, ReadModelWindowSortDirection,
        },
        request_context::{MessageId, Principal, RequestContext},
        unit_of_work::UnitOfWorkFactory,
    };
    use appletheia::infrastructure::postgresql::PgUnitOfWorkFactory;
    use banking_iam_application::{
        OrganizationAdminRelation, OrganizationInsertion, OrganizationJoinRequestInsertion,
        OrganizationJoinRequestListSortKey, OrganizationJoinRequestManagerRelation,
        OrganizationJoinRequestPrivateListQuery, OrganizationJoinRequestPrivateListQueryHandler,
        OrganizationJoinRequestPrivateQuery, OrganizationJoinRequestPrivateQueryHandler,
        OrganizationJoinRequestPrivateQueryHandlerError, OrganizationJoinRequestProjectionStore,
        OrganizationJoinRequestReadModelFilter, OrganizationJoinRequestRequesterRelation,
        OrganizationProjectionStore, OrganizationReadModel, UserInsertion, UserOwnerRelation,
        UserProjectionStore, UserReadModel,
    };
    use banking_iam_domain::{
        Organization, OrganizationDisplayName, OrganizationHandle, OrganizationId,
        OrganizationJoinRequest, OrganizationOwner, OrganizationStatus, User, UserId, UserStatus,
    };
    use jiff::Timestamp;
    use sqlx::PgPool;
    use url::Url;
    use uuid::Uuid;

    fn organization_reader() -> PgOrganizationReadModelReader {
        PgOrganizationReadModelReader::new(PgOrganizationReadModelReaderConfig {
            picture_base_url: Url::parse("https://example.com/organizations/").unwrap(),
        })
    }

    fn user_reader() -> PgUserReadModelReader {
        PgUserReadModelReader::new(PgUserReadModelReaderConfig {
            picture_base_url: Url::parse("https://example.com/users/").unwrap(),
        })
    }

    fn context(user_id: UserId) -> RequestContext {
        RequestContext::new(
            Uuid::now_v7().into(),
            MessageId::new(),
            Principal::Authenticated {
                subject: AggregateRef::from_id::<User>(user_id),
            },
        )
        .unwrap()
    }

    async fn insert_organization(uow: &mut PgUnitOfWork, id: OrganizationId, handle: &str) {
        PgOrganizationProjectionStore
            .insert_organization(
                uow,
                OrganizationInsertion {
                    id,
                    status: OrganizationStatus::Active,
                    created_at: Timestamp::UNIX_EPOCH.into(),
                    owner: OrganizationOwner::User(UserId::new()),
                    handle: OrganizationHandle::try_from(handle).unwrap(),
                    display_name: OrganizationDisplayName::try_from("Acme").unwrap(),
                },
            )
            .await
            .unwrap();
    }

    fn join_request_insertion(
        organization_id: OrganizationId,
        requester_id: UserId,
    ) -> OrganizationJoinRequestInsertion {
        OrganizationJoinRequestInsertion {
            id: OrganizationJoinRequestId::new(),
            status: OrganizationJoinRequestStatus::Pending,
            created_at: Timestamp::UNIX_EPOCH.into(),
            organization_id,
            requester_id,
        }
    }

    async fn insert_user(uow: &mut PgUnitOfWork, id: UserId) {
        PgUserProjectionStore
            .insert_user(
                uow,
                UserInsertion {
                    id,
                    status: UserStatus::Active,
                    created_at: Timestamp::UNIX_EPOCH.into(),
                },
            )
            .await
            .unwrap();
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn private_query_tracks_public_resources_and_preserves_resolution_time(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let organization_id = OrganizationId::new();
        let requester_id = UserId::new();
        let insertion = join_request_insertion(organization_id, requester_id);
        let id = insertion.id;
        let created_at = insertion.created_at;
        let authenticated = context(requester_id);
        let handler = OrganizationJoinRequestPrivateQueryHandler::new(
            PgOrganizationJoinRequestReadModelReader,
            organization_reader(),
            user_reader(),
        );
        let query = OrganizationJoinRequestPrivateQuery {
            organization_join_request_id: id,
        };
        let requirement = RelationshipRequirement::Any(vec![
            RelationshipRequirement::check::<OrganizationJoinRequest>(
                id,
                OrganizationJoinRequestRequesterRelation::REF,
            ),
            RelationshipRequirement::check::<OrganizationJoinRequest>(
                id,
                OrganizationJoinRequestManagerRelation::REF,
            ),
        ]);
        assert_eq!(
            handler.authorization_plan(&query).unwrap(),
            AuthorizationPlan::OnlyPrincipals(vec![
                PrincipalRequirement::AuthenticatedWithRelationship(requirement),
            ])
        );
        assert!(matches!(
            handler
                .handle(&mut uow, &authenticated, query.clone())
                .await,
            Err(OrganizationJoinRequestPrivateQueryHandlerError::NotFound)
        ));
        PgOrganizationJoinRequestProjectionStore
            .insert_organization_join_request(&mut uow, insertion)
            .await
            .unwrap();
        let pending = handler
            .handle(&mut uow, &authenticated, query.clone())
            .await
            .unwrap();
        assert!(pending.included.is_empty());
        let view = pending.data.unwrap();
        assert_eq!(view.filter, OrganizationJoinRequestReadModelFilter::Private);
        assert_eq!(
            view.read_model.status,
            OrganizationJoinRequestStatus::Pending
        );
        assert_eq!(view.read_model.created_at, created_at);
        assert_eq!(view.read_model.resolved_at, None);

        insert_organization(&mut uow, organization_id, "acme").await;
        insert_user(&mut uow, requester_id).await;
        let document = handler
            .handle(&mut uow, &authenticated, query.clone())
            .await
            .unwrap();
        assert_eq!(
            document.read_model_refs(),
            [
                ReadModelRef::new::<OrganizationJoinRequestReadModel>(id),
                ReadModelRef::new::<OrganizationReadModel>(organization_id),
                ReadModelRef::new::<UserReadModel>(requester_id),
            ]
        );
        let value = serde_json::to_value(document.try_into_resource_document().unwrap()).unwrap();
        for resource in value["included"].as_array().unwrap() {
            assert!(resource["attributes"].get("status").is_none());
            assert!(resource.get("relationships").is_none());
        }

        PgOrganizationJoinRequestProjectionStore
            .update_status_and_resolved_at(
                &mut uow,
                id,
                OrganizationJoinRequestStatus::Approved,
                Timestamp::from_second(21).unwrap().into(),
            )
            .await
            .unwrap();
        let approved = handler
            .handle(&mut uow, &authenticated, query)
            .await
            .unwrap();
        let resource = approved.try_into_resource_document().unwrap();
        let approved_document = serde_json::to_value(resource).unwrap();
        assert_eq!(
            approved_document["data"]["attributes"]["status"],
            "approved"
        );
        assert_eq!(
            approved_document["data"]["attributes"]["resolved_at"],
            "1970-01-01T00:00:21Z"
        );
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn list_authorizes_each_scope_and_includes_distinct_related_resources(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let organization_id = OrganizationId::new();
        let other_organization = OrganizationId::new();
        let requester_id = UserId::new();
        let other_requester = UserId::new();
        let admin_id = UserId::new();
        insert_organization(&mut uow, organization_id, "acme").await;
        insert_organization(&mut uow, other_organization, "other").await;
        for id in [requester_id, other_requester] {
            insert_user(&mut uow, id).await;
        }
        let canceled = join_request_insertion(organization_id, requester_id);
        let canceled_id = canceled.id;
        let resolved_at = Timestamp::from_second(12).unwrap().into();
        PgOrganizationJoinRequestProjectionStore
            .insert_organization_join_request(&mut uow, canceled)
            .await
            .unwrap();
        PgOrganizationJoinRequestProjectionStore
            .update_status_and_resolved_at(
                &mut uow,
                canceled_id,
                OrganizationJoinRequestStatus::Canceled,
                resolved_at,
            )
            .await
            .unwrap();
        for insertion in [
            join_request_insertion(organization_id, requester_id),
            join_request_insertion(organization_id, other_requester),
            join_request_insertion(other_organization, requester_id),
        ] {
            PgOrganizationJoinRequestProjectionStore
                .insert_organization_join_request(&mut uow, insertion)
                .await
                .unwrap();
        }
        let handler = OrganizationJoinRequestPrivateListQueryHandler::new(
            PgOrganizationJoinRequestReadModelReader,
            organization_reader(),
            user_reader(),
        );
        let query = |scope, statuses| OrganizationJoinRequestPrivateListQuery {
            criteria: OrganizationJoinRequestListCriteria { scope, statuses },
            window: ReadModelWindowRequest::Unordered {
                limit: ReadModelWindowSize::new(10).unwrap(),
            },
        };
        let by_organization = query(
            OrganizationJoinRequestListScope::Organization(organization_id),
            None,
        );
        let by_requester = query(
            OrganizationJoinRequestListScope::Requester(requester_id),
            None,
        );
        for (request, requirement) in [
            (
                &by_organization,
                RelationshipRequirement::check::<Organization>(
                    organization_id,
                    OrganizationAdminRelation::REF,
                ),
            ),
            (
                &by_requester,
                RelationshipRequirement::check::<User>(requester_id, UserOwnerRelation::REF),
            ),
        ] {
            assert_eq!(
                handler.authorization_plan(request).unwrap(),
                AuthorizationPlan::OnlyPrincipals(vec![
                    PrincipalRequirement::AuthenticatedWithRelationship(requirement)
                ])
            );
        }
        let managed = handler
            .handle(&mut uow, &context(admin_id), by_organization)
            .await
            .unwrap();
        assert!(managed.meta.is_none());
        assert_eq!(managed.data.len(), 3);
        assert!(
            managed
                .data
                .iter()
                .all(|view| view.read_model.organization_id == organization_id
                    && view.filter == OrganizationJoinRequestReadModelFilter::PrivateWithRequester)
        );
        assert_eq!(managed.included.len(), 2);
        for id in [requester_id, other_requester] {
            assert!(
                managed
                    .read_model_refs()
                    .contains(&ReadModelRef::new::<UserReadModel>(id))
            );
        }

        let authenticated = context(requester_id);
        let submitted = handler
            .handle(&mut uow, &authenticated, by_requester)
            .await
            .unwrap();
        assert_eq!(submitted.data.len(), 3);
        assert!(
            submitted
                .data
                .iter()
                .all(|view| view.read_model.requester_id == requester_id
                    && view.filter
                        == OrganizationJoinRequestReadModelFilter::PrivateWithOrganization)
        );
        assert_eq!(submitted.included.len(), 2);
        let refs = submitted.read_model_refs();
        for id in [organization_id, other_organization] {
            assert!(refs.contains(&ReadModelRef::new::<OrganizationReadModel>(id)));
        }

        let scope = OrganizationJoinRequestListScope::Requester(requester_id);
        let empty = handler
            .handle(&mut uow, &authenticated, query(scope, Some(vec![])))
            .await
            .unwrap();
        assert!(empty.data.is_empty() && empty.included.is_empty());
        PgOrganizationProjectionStore
            .update_status(&mut uow, organization_id, OrganizationStatus::Deleted)
            .await
            .unwrap();
        let history = handler
            .handle(
                &mut uow,
                &authenticated,
                query(
                    scope,
                    Some(vec![
                        OrganizationJoinRequestStatus::Rejected,
                        OrganizationJoinRequestStatus::Canceled,
                    ]),
                ),
            )
            .await
            .unwrap();
        assert_eq!(history.data.len(), 1);
        assert_eq!(
            history.data[0].read_model.status,
            OrganizationJoinRequestStatus::Canceled
        );
        assert_eq!(history.data[0].read_model.resolved_at, Some(resolved_at));
        assert!(history.included.is_empty());
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn join_request_windows_apply_scope_and_status_before_pagination(pool: PgPool) {
        use ReadModelWindowSortDirection::{Asc, Desc};
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let organization_id = OrganizationId::new();
        let [a, b, c, d, e] = [1, 2, 3, 4, 5]
            .map(|id| OrganizationJoinRequestId::try_from_uuid(Uuid::from_u128(id)).unwrap());
        for (id, organization, created) in [
            (a, organization_id, 2),
            (b, OrganizationId::new(), 2),
            (c, organization_id, 2),
            (d, organization_id, 2),
            (e, organization_id, 1),
        ] {
            let insertion = OrganizationJoinRequestInsertion {
                id,
                created_at: Timestamp::from_second(created).unwrap().into(),
                ..join_request_insertion(organization, UserId::new())
            };
            PgOrganizationJoinRequestProjectionStore
                .insert_organization_join_request(&mut uow, insertion)
                .await
                .unwrap();
        }
        PgOrganizationJoinRequestProjectionStore
            .update_status_and_resolved_at(
                &mut uow,
                c,
                OrganizationJoinRequestStatus::Rejected,
                Timestamp::from_second(5).unwrap().into(),
            )
            .await
            .unwrap();
        let handler = OrganizationJoinRequestPrivateListQueryHandler::new(
            PgOrganizationJoinRequestReadModelReader,
            organization_reader(),
            user_reader(),
        );
        let authenticated = context(UserId::new());
        let one = ReadModelWindowSize::new(1).unwrap();
        let two = ReadModelWindowSize::new(2).unwrap();
        let query = |window| OrganizationJoinRequestPrivateListQuery {
            criteria: OrganizationJoinRequestListCriteria {
                scope: OrganizationJoinRequestListScope::Organization(organization_id),
                statuses: Some(vec![OrganizationJoinRequestStatus::Pending]),
            },
            window,
        };
        for (key, direction, [first, middle, last]) in [
            (OrganizationJoinRequestListSortKey::Id, Asc, [a, d, e]),
            (OrganizationJoinRequestListSortKey::Id, Desc, [e, d, a]),
            (
                OrganizationJoinRequestListSortKey::CreatedAt,
                Asc,
                [e, a, d],
            ),
            (
                OrganizationJoinRequestListSortKey::CreatedAt,
                Desc,
                [d, a, e],
            ),
        ] {
            let sort = ReadModelWindowSort { key, direction };
            let initial = query(ReadModelWindowRequest::Ordered { sort, limit: two });
            let page = handler
                .handle(&mut uow, &authenticated, initial)
                .await
                .unwrap();
            assert_eq!(
                page.data
                    .iter()
                    .map(|view| view.read_model.id)
                    .collect::<Vec<_>>(),
                [first, middle]
            );
            assert!(page.included.is_empty());
            let window = page.meta.unwrap().window.unwrap();
            assert!(!window.has_before && window.has_after);
            let cursor = window.end_cursor.unwrap();
            assert_eq!(cursor.sort(), sort);
            let encoded = cursor.try_into_resource_window_cursor().unwrap();
            assert_eq!(
                OrganizationJoinRequestListCursor::try_from_resource_window_cursor(encoded)
                    .unwrap(),
                cursor
            );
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
                    .handle(&mut uow, &authenticated, query(request))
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
    }
}
