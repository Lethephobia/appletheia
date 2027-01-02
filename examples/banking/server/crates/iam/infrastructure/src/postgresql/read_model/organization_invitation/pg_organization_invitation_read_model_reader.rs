use appletheia::{
    application::read_model::{ReadModelWindow, ReadModelWindowRequest},
    domain::AggregateId,
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    OrganizationInvitationListCriteria, OrganizationInvitationListCursor,
    OrganizationInvitationListScope, OrganizationInvitationReadModel,
    OrganizationInvitationReadModelPage, OrganizationInvitationReadModelReader,
    OrganizationInvitationReadModelReaderError,
};
use banking_iam_domain::{OrganizationInvitationId, OrganizationInvitationStatus};
use sqlx::{Postgres, QueryBuilder};

use super::super::pg_window_page::PgWindowPage;
use super::pg_organization_invitation_row::PgOrganizationInvitationRow;

pub struct PgOrganizationInvitationReadModelReader;

impl OrganizationInvitationReadModelReader for PgOrganizationInvitationReadModelReader {
    type Uow = PgUnitOfWork;

    async fn find(
        &self,
        uow: &mut Self::Uow,
        organization_invitation_id: OrganizationInvitationId,
    ) -> Result<Option<OrganizationInvitationReadModel>, OrganizationInvitationReadModelReaderError>
    {
        let row = sqlx::query_as::<_, PgOrganizationInvitationRow>(
            "SELECT id, status, created_at, issued_at, expires_at, resolved_at,
                    organization_id, invitee_id, issuer_user_id
             FROM organization_invitations
             WHERE id = $1",
        )
        .bind(organization_invitation_id.value())
        .fetch_optional(&mut **uow.transaction_mut())
        .await
        .map_err(|source| {
            OrganizationInvitationReadModelReaderError::Persistence(Box::new(source))
        })?;
        row.map(OrganizationInvitationReadModel::try_from)
            .transpose()
            .map_err(|source| {
                OrganizationInvitationReadModelReaderError::InvalidData(Box::new(source))
            })
    }

    async fn list(
        &self,
        uow: &mut Self::Uow,
        criteria: OrganizationInvitationListCriteria,
        window: ReadModelWindowRequest<OrganizationInvitationListCursor>,
    ) -> Result<OrganizationInvitationReadModelPage, OrganizationInvitationReadModelReaderError>
    {
        let mut query = QueryBuilder::<Postgres>::new(
            "WITH visible_rows AS NOT MATERIALIZED (
                 SELECT id, status, created_at, issued_at, expires_at, resolved_at,
                        organization_id, invitee_id, issuer_user_id
                 FROM organization_invitations
                 WHERE ",
        );
        match criteria.scope {
            OrganizationInvitationListScope::Organization(id) => {
                query.push("organization_id = ").push_bind(id.value())
            }
            OrganizationInvitationListScope::Invitee(id) => {
                query.push("invitee_id = ").push_bind(id.value())
            }
        };
        if let Some(statuses) = criteria.statuses {
            let values: Vec<_> = statuses
                .into_iter()
                .map(|status| match status {
                    OrganizationInvitationStatus::Pending => "pending",
                    OrganizationInvitationStatus::Accepted => "accepted",
                    OrganizationInvitationStatus::Declined => "declined",
                    OrganizationInvitationStatus::Canceled => "canceled",
                })
                .collect();
            query.push(" AND status = ANY(").push_bind(values).push(")");
        }
        query.push(") ");
        let page = PgWindowPage::<PgOrganizationInvitationRow>::fetch(uow, query, window)
            .await
            .map_err(|source| {
                OrganizationInvitationReadModelReaderError::Persistence(Box::new(source))
            })?;
        let invitations = page
            .rows
            .into_iter()
            .map(OrganizationInvitationReadModel::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|source| {
                OrganizationInvitationReadModelReaderError::InvalidData(Box::new(source))
            })?;
        let result_window = page.sort.map(|order| ReadModelWindow {
            start_cursor: invitations
                .first()
                .map(|invitation| invitation.to_cursor(order)),
            end_cursor: invitations
                .last()
                .map(|invitation| invitation.to_cursor(order)),
            has_before: page.has_before,
            has_after: page.has_after,
        });
        Ok(OrganizationInvitationReadModelPage {
            invitations,
            window: result_window,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PgOrganizationInvitationProjectionStore, PgOrganizationProjectionStore,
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
        OrganizationAdminRelation, OrganizationInsertion, OrganizationInvitationInsertion,
        OrganizationInvitationInviteeRelation, OrganizationInvitationListSortKey,
        OrganizationInvitationManagerRelation, OrganizationInvitationPrivateListQuery,
        OrganizationInvitationPrivateListQueryHandler, OrganizationInvitationPrivateQuery,
        OrganizationInvitationPrivateQueryHandler, OrganizationInvitationPrivateQueryHandlerError,
        OrganizationInvitationProjectionStore, OrganizationInvitationReadModelFilter,
        OrganizationProjectionStore, OrganizationReadModel, UserInsertion, UserOwnerRelation,
        UserProjectionStore, UserReadModel,
    };
    use banking_iam_domain::{
        Organization, OrganizationDisplayName, OrganizationHandle, OrganizationId,
        OrganizationInvitation, OrganizationInvitationIssuer, OrganizationOwner,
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

    fn invitation_insertion(
        organization_id: OrganizationId,
        invitee_id: UserId,
        issuer: OrganizationInvitationIssuer,
    ) -> OrganizationInvitationInsertion {
        OrganizationInvitationInsertion {
            id: OrganizationInvitationId::new(),
            status: OrganizationInvitationStatus::Pending,
            created_at: Timestamp::UNIX_EPOCH.into(),
            issued_at: Timestamp::UNIX_EPOCH.into(),
            expires_at: Timestamp::from_second(10).unwrap().into(),
            organization_id,
            invitee_id,
            issuer,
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
    async fn private_query_tracks_public_resources_and_follows_reissue(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let organization_id = OrganizationId::new();
        let invitee_id = UserId::new();
        let issuer_id = UserId::new();
        let insertion = invitation_insertion(
            organization_id,
            invitee_id,
            OrganizationInvitationIssuer::User(issuer_id),
        );
        let id = insertion.id;
        let created_at = insertion.created_at;
        let authenticated = context(invitee_id);
        let handler = OrganizationInvitationPrivateQueryHandler::new(
            PgOrganizationInvitationReadModelReader,
            organization_reader(),
            user_reader(),
        );
        let query = OrganizationInvitationPrivateQuery {
            organization_invitation_id: id,
        };
        let requirement = RelationshipRequirement::Any(vec![
            RelationshipRequirement::check::<OrganizationInvitation>(
                id,
                OrganizationInvitationInviteeRelation::REF,
            ),
            RelationshipRequirement::check::<OrganizationInvitation>(
                id,
                OrganizationInvitationManagerRelation::REF,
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
            Err(OrganizationInvitationPrivateQueryHandlerError::NotFound)
        ));
        PgOrganizationInvitationProjectionStore
            .insert_organization_invitation(&mut uow, insertion)
            .await
            .unwrap();
        let pending = handler
            .handle(&mut uow, &authenticated, query.clone())
            .await
            .unwrap();
        assert!(pending.included.is_empty());
        assert_eq!(
            pending.data.unwrap().filter,
            OrganizationInvitationReadModelFilter::Private
        );

        insert_organization(&mut uow, organization_id, "acme").await;
        insert_user(&mut uow, invitee_id).await;
        insert_user(&mut uow, issuer_id).await;
        let document = handler
            .handle(&mut uow, &authenticated, query.clone())
            .await
            .unwrap();
        assert_eq!(
            document.read_model_refs(),
            [
                ReadModelRef::new::<OrganizationInvitationReadModel>(id),
                ReadModelRef::new::<OrganizationReadModel>(organization_id),
                ReadModelRef::new::<UserReadModel>(invitee_id),
                ReadModelRef::new::<UserReadModel>(issuer_id),
            ]
        );
        let value = serde_json::to_value(document.try_into_resource_document().unwrap()).unwrap();
        for resource in value["included"].as_array().unwrap() {
            assert!(resource["attributes"].get("status").is_none());
            assert!(resource.get("relationships").is_none());
        }

        let issued_at = Timestamp::from_second(11).unwrap().into();
        let expires_at = Timestamp::from_second(20).unwrap().into();
        PgOrganizationInvitationProjectionStore
            .update_issuer_and_issued_at_and_expires_at(
                &mut uow,
                id,
                OrganizationInvitationIssuer::System,
                issued_at,
                expires_at,
            )
            .await
            .unwrap();
        let reissued = handler
            .handle(&mut uow, &authenticated, query.clone())
            .await
            .unwrap();
        assert_eq!(reissued.included.len(), 2);
        let model = reissued.data.unwrap().read_model;
        assert_eq!(model.id, id);
        assert_eq!(model.created_at, created_at);
        assert_eq!(model.issued_at, issued_at);
        assert_eq!(model.expires_at, expires_at);
        assert_eq!(model.resolved_at, None);
        assert_eq!(model.issuer, OrganizationInvitationIssuer::System);

        PgOrganizationInvitationProjectionStore
            .update_status_and_resolved_at(
                &mut uow,
                id,
                OrganizationInvitationStatus::Canceled,
                Timestamp::from_second(21).unwrap().into(),
            )
            .await
            .unwrap();
        let canceled = handler
            .handle(&mut uow, &authenticated, query)
            .await
            .unwrap();
        let resource = canceled.try_into_resource_document().unwrap();
        let canceled_document = serde_json::to_value(resource).unwrap();
        assert_eq!(
            canceled_document["data"]["attributes"]["resolved_at"],
            "1970-01-01T00:00:21Z"
        );
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn list_authorizes_each_scope_and_includes_distinct_related_resources(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let organization_id = OrganizationId::new();
        let other_organization = OrganizationId::new();
        let invitee_id = UserId::new();
        let other_invitee = UserId::new();
        let issuer_id = UserId::new();
        let issuer = OrganizationInvitationIssuer::User(issuer_id);
        insert_organization(&mut uow, organization_id, "acme").await;
        insert_organization(&mut uow, other_organization, "other").await;
        for id in [invitee_id, other_invitee, issuer_id] {
            insert_user(&mut uow, id).await;
        }
        let canceled = invitation_insertion(organization_id, invitee_id, issuer);
        let canceled_id = canceled.id;
        let resolved_at = Timestamp::from_second(12).unwrap().into();
        PgOrganizationInvitationProjectionStore
            .insert_organization_invitation(&mut uow, canceled)
            .await
            .unwrap();
        PgOrganizationInvitationProjectionStore
            .update_status_and_resolved_at(
                &mut uow,
                canceled_id,
                OrganizationInvitationStatus::Canceled,
                resolved_at,
            )
            .await
            .unwrap();
        for insertion in [
            invitation_insertion(organization_id, invitee_id, issuer),
            invitation_insertion(
                organization_id,
                other_invitee,
                OrganizationInvitationIssuer::System,
            ),
            invitation_insertion(other_organization, invitee_id, issuer),
        ] {
            PgOrganizationInvitationProjectionStore
                .insert_organization_invitation(&mut uow, insertion)
                .await
                .unwrap();
        }
        let handler = OrganizationInvitationPrivateListQueryHandler::new(
            PgOrganizationInvitationReadModelReader,
            organization_reader(),
            user_reader(),
        );
        let query = |scope, statuses| OrganizationInvitationPrivateListQuery {
            criteria: OrganizationInvitationListCriteria { scope, statuses },
            window: ReadModelWindowRequest::Unordered {
                limit: ReadModelWindowSize::new(10).unwrap(),
            },
        };
        let by_organization = query(
            OrganizationInvitationListScope::Organization(organization_id),
            None,
        );
        let by_invitee = query(OrganizationInvitationListScope::Invitee(invitee_id), None);
        for (request, requirement) in [
            (
                &by_organization,
                RelationshipRequirement::check::<Organization>(
                    organization_id,
                    OrganizationAdminRelation::REF,
                ),
            ),
            (
                &by_invitee,
                RelationshipRequirement::check::<User>(invitee_id, UserOwnerRelation::REF),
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
            .handle(&mut uow, &context(issuer_id), by_organization)
            .await
            .unwrap();
        assert!(managed.meta.is_none());
        assert_eq!(managed.data.len(), 3);
        assert!(
            managed
                .data
                .iter()
                .all(|view| view.read_model.organization_id == organization_id
                    && view.filter
                        == OrganizationInvitationReadModelFilter::PrivateWithInviteeAndIssuer)
        );
        assert_eq!(managed.included.len(), 3);
        for id in [invitee_id, other_invitee, issuer_id] {
            assert!(
                managed
                    .read_model_refs()
                    .contains(&ReadModelRef::new::<UserReadModel>(id))
            );
        }

        let authenticated = context(invitee_id);
        let received = handler
            .handle(&mut uow, &authenticated, by_invitee)
            .await
            .unwrap();
        assert_eq!(received.data.len(), 3);
        assert!(
            received
                .data
                .iter()
                .all(|view| view.read_model.invitee_id == invitee_id
                    && view.filter
                        == OrganizationInvitationReadModelFilter::PrivateWithOrganizationAndIssuer)
        );
        assert_eq!(received.included.len(), 3);
        let refs = received.read_model_refs();
        assert!(refs.contains(&ReadModelRef::new::<UserReadModel>(issuer_id)));
        for id in [organization_id, other_organization] {
            assert!(refs.contains(&ReadModelRef::new::<OrganizationReadModel>(id)));
        }

        let scope = OrganizationInvitationListScope::Invitee(invitee_id);
        let empty = handler
            .handle(&mut uow, &authenticated, query(scope, Some(vec![])))
            .await
            .unwrap();
        assert!(empty.data.is_empty() && empty.included.is_empty());
        PgUserProjectionStore
            .update_status(&mut uow, issuer_id, UserStatus::Deleted)
            .await
            .unwrap();
        let history = handler
            .handle(
                &mut uow,
                &authenticated,
                query(
                    scope,
                    Some(vec![
                        OrganizationInvitationStatus::Declined,
                        OrganizationInvitationStatus::Canceled,
                    ]),
                ),
            )
            .await
            .unwrap();
        assert_eq!(history.data.len(), 1);
        assert_eq!(
            history.data[0].read_model.status,
            OrganizationInvitationStatus::Canceled
        );
        assert_eq!(history.data[0].read_model.resolved_at, Some(resolved_at));
        assert_eq!(history.included.len(), 1);
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn invitation_windows_apply_scope_and_status_before_pagination(pool: PgPool) {
        use ReadModelWindowSortDirection::{Asc, Desc};
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let organization_id = OrganizationId::new();
        let [a, b, c, d, e] = [1, 2, 3, 4, 5]
            .map(|id| OrganizationInvitationId::try_from_uuid(Uuid::from_u128(id)).unwrap());
        for (id, organization, created, issued, expires) in [
            (a, organization_id, 2, 4, 10),
            (b, OrganizationId::new(), 2, 3, 10),
            (c, organization_id, 2, 3, 10),
            (d, organization_id, 2, 3, 9),
            (e, organization_id, 1, 3, 10),
        ] {
            let insertion = OrganizationInvitationInsertion {
                id,
                created_at: Timestamp::from_second(created).unwrap().into(),
                issued_at: Timestamp::from_second(issued).unwrap().into(),
                expires_at: Timestamp::from_second(expires).unwrap().into(),
                ..invitation_insertion(
                    organization,
                    UserId::new(),
                    OrganizationInvitationIssuer::System,
                )
            };
            PgOrganizationInvitationProjectionStore
                .insert_organization_invitation(&mut uow, insertion)
                .await
                .unwrap();
        }
        PgOrganizationInvitationProjectionStore
            .update_status_and_resolved_at(
                &mut uow,
                c,
                OrganizationInvitationStatus::Accepted,
                Timestamp::from_second(5).unwrap().into(),
            )
            .await
            .unwrap();
        let handler = OrganizationInvitationPrivateListQueryHandler::new(
            PgOrganizationInvitationReadModelReader,
            organization_reader(),
            user_reader(),
        );
        let authenticated = context(UserId::new());
        let one = ReadModelWindowSize::new(1).unwrap();
        let two = ReadModelWindowSize::new(2).unwrap();
        let query = |window| OrganizationInvitationPrivateListQuery {
            criteria: OrganizationInvitationListCriteria {
                scope: OrganizationInvitationListScope::Organization(organization_id),
                statuses: Some(vec![OrganizationInvitationStatus::Pending]),
            },
            window,
        };
        for (key, direction, [first, middle, last]) in [
            (OrganizationInvitationListSortKey::Id, Asc, [a, d, e]),
            (OrganizationInvitationListSortKey::Id, Desc, [e, d, a]),
            (OrganizationInvitationListSortKey::CreatedAt, Asc, [e, a, d]),
            (
                OrganizationInvitationListSortKey::CreatedAt,
                Desc,
                [d, a, e],
            ),
            (OrganizationInvitationListSortKey::IssuedAt, Asc, [d, e, a]),
            (OrganizationInvitationListSortKey::IssuedAt, Desc, [a, e, d]),
            (OrganizationInvitationListSortKey::ExpiresAt, Asc, [d, a, e]),
            (
                OrganizationInvitationListSortKey::ExpiresAt,
                Desc,
                [e, a, d],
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
                OrganizationInvitationListCursor::try_from_resource_window_cursor(encoded).unwrap(),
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
