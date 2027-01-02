use appletheia::{
    application::read_model::{ReadModelWindow, ReadModelWindowRequest},
    domain::AggregateId,
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    OrganizationMembershipListCriteria, OrganizationMembershipListCursor,
    OrganizationMembershipListScope, OrganizationMembershipReadModel,
    OrganizationMembershipReadModelPage, OrganizationMembershipReadModelReader,
    OrganizationMembershipReadModelReaderError,
};
use banking_iam_domain::OrganizationMembershipId;
use sqlx::{Postgres, QueryBuilder};

use super::super::pg_window_page::PgWindowPage;
use super::pg_organization_membership_row::PgOrganizationMembershipRow;

pub struct PgOrganizationMembershipReadModelReader;

impl OrganizationMembershipReadModelReader for PgOrganizationMembershipReadModelReader {
    type Uow = PgUnitOfWork;

    async fn find_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        organization_membership_id: OrganizationMembershipId,
    ) -> Result<Option<OrganizationMembershipReadModel>, OrganizationMembershipReadModelReaderError>
    {
        let row = sqlx::query_as::<_, PgOrganizationMembershipRow>(
            "SELECT id, status, created_at, organization_id, user_id
             FROM organization_memberships
             WHERE status <> 'deleted' AND id = $1",
        )
        .bind(organization_membership_id.value())
        .fetch_optional(&mut **uow.transaction_mut())
        .await
        .map_err(|source| {
            OrganizationMembershipReadModelReaderError::Persistence(Box::new(source))
        })?;
        row.map(OrganizationMembershipReadModel::try_from)
            .transpose()
            .map_err(|source| {
                OrganizationMembershipReadModelReaderError::InvalidData(Box::new(source))
            })
    }

    async fn list_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        criteria: OrganizationMembershipListCriteria,
        window: ReadModelWindowRequest<OrganizationMembershipListCursor>,
    ) -> Result<OrganizationMembershipReadModelPage, OrganizationMembershipReadModelReaderError>
    {
        let mut query = QueryBuilder::<Postgres>::new(
            "WITH visible_rows AS NOT MATERIALIZED (
                 SELECT id, status, created_at, organization_id, user_id
                 FROM organization_memberships
                 WHERE status <> 'deleted'",
        );
        match criteria.scope {
            OrganizationMembershipListScope::Organization(id) => {
                query.push(" AND organization_id = ").push_bind(id.value())
            }
            OrganizationMembershipListScope::User(id) => {
                query.push(" AND user_id = ").push_bind(id.value())
            }
        };
        query.push(") ");
        let page = PgWindowPage::<PgOrganizationMembershipRow>::fetch(uow, query, window)
            .await
            .map_err(|source| {
                OrganizationMembershipReadModelReaderError::Persistence(Box::new(source))
            })?;
        let memberships = page
            .rows
            .into_iter()
            .map(OrganizationMembershipReadModel::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|source| {
                OrganizationMembershipReadModelReaderError::InvalidData(Box::new(source))
            })?;
        let window = page.sort.map(|order| ReadModelWindow {
            start_cursor: memberships
                .first()
                .map(|membership| membership.to_cursor(order)),
            end_cursor: memberships
                .last()
                .map(|membership| membership.to_cursor(order)),
            has_before: page.has_before,
            has_after: page.has_after,
        });
        Ok(OrganizationMembershipReadModelPage {
            memberships,
            window,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PgOrganizationMembershipProjectionStore, PgOrganizationProjectionStore,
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
            ReadModelDocument, ReadModelRef, ReadModelWindowSize, ReadModelWindowSort,
            ReadModelWindowSortDirection,
        },
        request_context::{MessageId, Principal, RequestContext},
        unit_of_work::UnitOfWorkFactory,
    };
    use appletheia::infrastructure::postgresql::PgUnitOfWorkFactory;
    use banking_iam_application::{
        OrganizationInsertion, OrganizationMemberRelation, OrganizationMembershipInsertion,
        OrganizationMembershipListSortKey, OrganizationMembershipManagerRelation,
        OrganizationMembershipPrivateListQuery, OrganizationMembershipPrivateListQueryHandler,
        OrganizationMembershipPrivateQuery, OrganizationMembershipPrivateQueryHandler,
        OrganizationMembershipPrivateQueryHandlerError, OrganizationMembershipProjectionStore,
        OrganizationMembershipReadModelFilter, OrganizationMembershipUserRelation,
        OrganizationProjectionStore, OrganizationReadModel, UserInsertion, UserOwnerRelation,
        UserProjectionStore, UserReadModel,
    };
    use banking_iam_domain::{
        Organization, OrganizationDisplayName, OrganizationHandle, OrganizationId,
        OrganizationMembership, OrganizationMembershipStatus, OrganizationOwner,
        OrganizationStatus, User, UserId, UserStatus,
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

    async fn insert_membership(
        uow: &mut PgUnitOfWork,
        id: OrganizationMembershipId,
        organization_id: OrganizationId,
        user_id: UserId,
        timestamp: i64,
    ) {
        PgOrganizationMembershipProjectionStore
            .insert_organization_membership(
                uow,
                OrganizationMembershipInsertion {
                    id,
                    status: OrganizationMembershipStatus::Active,
                    created_at: Timestamp::new(timestamp, 0).unwrap().into(),
                    organization_id,
                    user_id,
                },
            )
            .await
            .unwrap();
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn private_membership_includes_available_public_resources(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let id = OrganizationMembershipId::new();
        let organization_id = OrganizationId::new();
        let user_id = UserId::new();
        insert_membership(&mut uow, id, organization_id, user_id, 1).await;
        let handler = OrganizationMembershipPrivateQueryHandler::new(
            PgOrganizationMembershipReadModelReader,
            organization_reader(),
            user_reader(),
        );
        let query = OrganizationMembershipPrivateQuery {
            organization_membership_id: id,
        };
        let requirement = RelationshipRequirement::Any(vec![
            RelationshipRequirement::check::<OrganizationMembership>(
                id,
                OrganizationMembershipUserRelation::REF,
            ),
            RelationshipRequirement::check::<OrganizationMembership>(
                id,
                OrganizationMembershipManagerRelation::REF,
            ),
        ]);
        assert_eq!(
            handler.authorization_plan(&query).unwrap(),
            AuthorizationPlan::OnlyPrincipals(vec![
                PrincipalRequirement::AuthenticatedWithRelationship(requirement),
            ])
        );
        let authenticated = context(user_id);
        let pending = handler
            .handle(&mut uow, &authenticated, query.clone())
            .await
            .unwrap();
        assert!(pending.included.is_empty());
        let membership = pending.data.unwrap();
        assert_eq!(
            membership.filter,
            OrganizationMembershipReadModelFilter::Private
        );
        assert_eq!(membership.read_model.organization_id, organization_id);
        assert_eq!(membership.read_model.user_id, user_id);

        insert_organization(&mut uow, organization_id, "acme").await;
        PgUserProjectionStore
            .insert_user(
                &mut uow,
                UserInsertion {
                    id: user_id,
                    status: UserStatus::Active,
                    created_at: Timestamp::UNIX_EPOCH.into(),
                },
            )
            .await
            .unwrap();
        let document = handler
            .handle(&mut uow, &authenticated, query.clone())
            .await
            .unwrap();
        assert_eq!(
            document.read_model_refs(),
            [
                ReadModelRef::new::<OrganizationMembershipReadModel>(id),
                ReadModelRef::new::<OrganizationReadModel>(organization_id),
                ReadModelRef::new::<UserReadModel>(user_id),
            ]
        );
        let value = serde_json::to_value(document.try_into_resource_document().unwrap()).unwrap();
        for resource in value["included"].as_array().unwrap() {
            assert!(resource["attributes"].get("status").is_none());
            assert!(resource.get("relationships").is_none());
        }

        PgOrganizationMembershipProjectionStore
            .update_status(&mut uow, id, OrganizationMembershipStatus::Deleted)
            .await
            .unwrap();
        assert!(matches!(
            handler.handle(&mut uow, &authenticated, query).await,
            Err(OrganizationMembershipPrivateQueryHandlerError::NotFound)
        ));
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn lists_scope_memberships_and_include_only_the_other_side(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let organization_id = OrganizationId::new();
        let other_organization = OrganizationId::new();
        let user_id = UserId::new();
        let other_user = UserId::new();
        let authenticated = context(user_id);
        insert_organization(&mut uow, organization_id, "acme").await;
        insert_organization(&mut uow, other_organization, "other").await;
        for id in [user_id, other_user] {
            PgUserProjectionStore
                .insert_user(
                    &mut uow,
                    UserInsertion {
                        id,
                        status: UserStatus::Active,
                        created_at: Timestamp::UNIX_EPOCH.into(),
                    },
                )
                .await
                .unwrap();
        }
        for (organization, user) in [
            (organization_id, user_id),
            (organization_id, other_user),
            (other_organization, user_id),
            (other_organization, other_user),
        ] {
            insert_membership(
                &mut uow,
                OrganizationMembershipId::new(),
                organization,
                user,
                1,
            )
            .await;
        }

        let handler = OrganizationMembershipPrivateListQueryHandler::new(
            PgOrganizationMembershipReadModelReader,
            organization_reader(),
            user_reader(),
        );
        let window = ReadModelWindowRequest::Unordered {
            limit: ReadModelWindowSize::new(10).unwrap(),
        };
        let by_organization = OrganizationMembershipPrivateListQuery {
            criteria: OrganizationMembershipListCriteria {
                scope: OrganizationMembershipListScope::Organization(organization_id),
            },
            window: window.clone(),
        };
        let by_user = OrganizationMembershipPrivateListQuery {
            criteria: OrganizationMembershipListCriteria {
                scope: OrganizationMembershipListScope::User(user_id),
            },
            window,
        };
        assert_eq!(
            handler.authorization_plan(&by_organization).unwrap(),
            AuthorizationPlan::OnlyPrincipals(vec![
                PrincipalRequirement::AuthenticatedWithRelationship(
                    RelationshipRequirement::check::<Organization>(
                        organization_id,
                        OrganizationMemberRelation::REF
                    )
                ),
            ])
        );
        assert_eq!(
            handler.authorization_plan(&by_user).unwrap(),
            AuthorizationPlan::OnlyPrincipals(vec![
                PrincipalRequirement::AuthenticatedWithRelationship(
                    RelationshipRequirement::check::<User>(user_id, UserOwnerRelation::REF)
                ),
            ])
        );

        let users = handler
            .handle(&mut uow, &authenticated, by_organization.clone())
            .await
            .unwrap();
        assert!(users.meta.is_none());
        assert_eq!(users.data.len(), 2);
        assert!(
            users
                .data
                .iter()
                .all(|view| view.read_model.organization_id == organization_id
                    && view.filter == OrganizationMembershipReadModelFilter::PrivateWithUser)
        );
        let affiliations = handler
            .handle(&mut uow, &authenticated, by_user.clone())
            .await
            .unwrap();
        assert!(affiliations.meta.is_none());
        assert_eq!(affiliations.data.len(), 2);
        assert!(
            affiliations
                .data
                .iter()
                .all(|view| view.read_model.user_id == user_id
                    && view.filter
                        == OrganizationMembershipReadModelFilter::PrivateWithOrganization)
        );
        for (document, key) in [(users, "user"), (affiliations, "organization")] {
            let value =
                serde_json::to_value(document.try_into_resource_document().unwrap()).unwrap();
            assert_eq!(value["included"].as_array().unwrap().len(), 2);
            for i in 0..2 {
                let included = &value["included"][i];
                assert_eq!(included["type"], key);
                assert_eq!(
                    included["id"],
                    value["data"][i]["relationships"][key]["data"]["id"]
                );
                assert!(included["attributes"].get("status").is_none());
                assert!(included.get("relationships").is_none());
            }
        }

        let limit = ReadModelWindowSize::new(1).unwrap();
        let first = handler
            .handle(
                &mut uow,
                &authenticated,
                OrganizationMembershipPrivateListQuery {
                    criteria: by_user.criteria.clone(),
                    window: ReadModelWindowRequest::Ordered {
                        sort: ReadModelWindowSort {
                            key: OrganizationMembershipListSortKey::Id,
                            direction: ReadModelWindowSortDirection::Asc,
                        },
                        limit,
                    },
                },
            )
            .await
            .unwrap();
        let cursor = first
            .meta
            .as_ref()
            .unwrap()
            .window
            .as_ref()
            .unwrap()
            .end_cursor
            .unwrap();
        let second = handler
            .handle(
                &mut uow,
                &authenticated,
                OrganizationMembershipPrivateListQuery {
                    criteria: by_user.criteria.clone(),
                    window: ReadModelWindowRequest::After { cursor, limit },
                },
            )
            .await
            .unwrap();
        assert_ne!(first.data[0].read_model.id, second.data[0].read_model.id);
        for page in [first, second] {
            assert_eq!(page.data.len(), 1);
            assert_eq!(page.data[0].read_model.user_id, user_id);
            assert_eq!(page.included.len(), 1);
            assert_eq!(
                page.read_model_refs(),
                [
                    ReadModelRef::new::<OrganizationMembershipReadModel>(
                        page.data[0].read_model.id
                    ),
                    ReadModelRef::new::<OrganizationReadModel>(
                        page.data[0].read_model.organization_id
                    ),
                ]
            );
        }

        PgUserProjectionStore
            .update_status(&mut uow, other_user, UserStatus::Deleted)
            .await
            .unwrap();
        PgOrganizationProjectionStore
            .update_status(&mut uow, other_organization, OrganizationStatus::Deleted)
            .await
            .unwrap();
        let remaining_users = handler
            .handle(&mut uow, &authenticated, by_organization)
            .await
            .unwrap();
        let remaining_organizations = handler
            .handle(&mut uow, &authenticated, by_user)
            .await
            .unwrap();
        assert_eq!(remaining_users.data.len(), 2);
        assert_eq!(remaining_users.included.len(), 1);
        assert_eq!(remaining_organizations.data.len(), 2);
        assert_eq!(remaining_organizations.included.len(), 1);
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn membership_windows_apply_scope_and_status_before_pagination(pool: PgPool) {
        use ReadModelWindowSortDirection::{Asc, Desc};

        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let organization_id = OrganizationId::new();
        let [a, b, c, d, e] = [1, 2, 3, 4, 5]
            .map(|id| OrganizationMembershipId::try_from_uuid(Uuid::from_u128(id)).unwrap());
        for (id, organization, timestamp) in [
            (a, organization_id, 2),
            (b, OrganizationId::new(), 2),
            (c, organization_id, 2),
            (d, organization_id, 2),
            (e, organization_id, 1),
        ] {
            insert_membership(&mut uow, id, organization, UserId::new(), timestamp).await;
        }
        PgOrganizationMembershipProjectionStore
            .update_status(&mut uow, c, OrganizationMembershipStatus::Deleted)
            .await
            .unwrap();
        let handler = OrganizationMembershipPrivateListQueryHandler::new(
            PgOrganizationMembershipReadModelReader,
            organization_reader(),
            user_reader(),
        );
        let authenticated = context(UserId::new());
        let one = ReadModelWindowSize::new(1).unwrap();
        let two = ReadModelWindowSize::new(2).unwrap();
        let query = |window| OrganizationMembershipPrivateListQuery {
            criteria: OrganizationMembershipListCriteria {
                scope: OrganizationMembershipListScope::Organization(organization_id),
            },
            window,
        };
        for (key, direction, [first, middle, last]) in [
            (OrganizationMembershipListSortKey::Id, Asc, [a, d, e]),
            (OrganizationMembershipListSortKey::Id, Desc, [e, d, a]),
            (OrganizationMembershipListSortKey::CreatedAt, Asc, [e, a, d]),
            (
                OrganizationMembershipListSortKey::CreatedAt,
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
