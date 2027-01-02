use appletheia::{
    application::read_model::{ReadModelWindow, ReadModelWindowRequest},
    domain::AggregateId,
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    UserListCriteria, UserListCursor, UserLookupKey, UserReadModel, UserReadModelPage,
    UserReadModelReader, UserReadModelReaderError,
};
use banking_iam_domain::UserId;
use sqlx::{Postgres, QueryBuilder};

use super::super::pg_window_page::PgWindowPage;
use super::{PgUserReadModelReaderConfig, pg_user_row::PgUserRow};

pub struct PgUserReadModelReader {
    config: PgUserReadModelReaderConfig,
}

impl PgUserReadModelReader {
    pub fn new(config: PgUserReadModelReaderConfig) -> Self {
        Self { config }
    }
}

impl UserReadModelReader for PgUserReadModelReader {
    type Uow = PgUnitOfWork;

    async fn find_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        lookup_key: UserLookupKey,
    ) -> Result<Option<UserReadModel>, UserReadModelReaderError> {
        let mut query = QueryBuilder::<Postgres>::new(
            "SELECT id, status, created_at, username, display_name, bio, picture, identity_ids
             FROM users
             WHERE status <> 'deleted'",
        );
        match &lookup_key {
            UserLookupKey::Id(id) => query.push(" AND id = ").push_bind(id.value()),
            UserLookupKey::Username(username) => {
                query.push(" AND username = ").push_bind(username.value())
            }
        };
        let mut rows = query
            .push(" LIMIT 2")
            .build_query_as::<PgUserRow>()
            .fetch_all(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;
        if rows.len() > 1 {
            return Err(UserReadModelReaderError::AmbiguousUsername);
        }
        let row = rows.pop();
        row.map(|row| row.try_into_read_model(&self.config.picture_base_url))
            .transpose()
            .map_err(|source| UserReadModelReaderError::InvalidData(Box::new(source)))
    }

    async fn find_by_ids_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        ids: &[UserId],
    ) -> Result<Vec<UserReadModel>, UserReadModelReaderError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let values: Vec<_> = ids.iter().map(AggregateId::value).collect();
        let rows = sqlx::query_as::<_, PgUserRow>(
            "SELECT id, status, created_at, username, display_name, bio, picture, identity_ids
             FROM users
             WHERE status <> 'deleted' AND id = ANY($1)
             ORDER BY array_position($1, id)",
        )
        .bind(&values)
        .fetch_all(&mut **uow.transaction_mut())
        .await
        .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;
        rows.into_iter()
            .map(|row| row.try_into_read_model(&self.config.picture_base_url))
            .collect::<Result<_, _>>()
            .map_err(|source| UserReadModelReaderError::InvalidData(Box::new(source)))
    }

    async fn list_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        criteria: UserListCriteria,
        window: ReadModelWindowRequest<UserListCursor>,
    ) -> Result<UserReadModelPage, UserReadModelReaderError> {
        let mut query = QueryBuilder::<Postgres>::new(
            "WITH visible_rows AS NOT MATERIALIZED (
                 SELECT id, status, created_at, username, display_name, bio, picture, identity_ids
                 FROM users
                 WHERE status <> 'deleted'",
        );
        if let Some(usernames) = criteria.usernames {
            let usernames: Vec<String> = usernames.into_iter().map(String::from).collect();
            query
                .push(" AND username = ANY(")
                .push_bind(usernames)
                .push(")");
        }
        query.push(") ");
        let page = PgWindowPage::<PgUserRow>::fetch(uow, query, window)
            .await
            .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;
        let users = page
            .rows
            .into_iter()
            .map(|row| row.try_into_read_model(&self.config.picture_base_url))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|source| UserReadModelReaderError::InvalidData(Box::new(source)))?;
        let window = page.sort.map(|order| ReadModelWindow {
            start_cursor: users.first().map(|user| user.to_cursor(order)),
            end_cursor: users.last().map(|user| user.to_cursor(order)),
            has_before: page.has_before,
            has_after: page.has_after,
        });
        Ok(UserReadModelPage { users, window })
    }
}

#[cfg(test)]
mod tests {
    use crate::PgUserProjectionStore;
    use appletheia::application::{
        query::QueryHandler,
        read_model::{
            ReadModelDocument, ReadModelWindowCursor, ReadModelWindowSize, ReadModelWindowSort,
            ReadModelWindowSortDirection,
        },
        request_context::{MessageId, Principal, RequestContext},
        unit_of_work::UnitOfWorkFactory,
    };
    use appletheia::domain::EventOccurredAt;
    use appletheia::infrastructure::postgresql::PgUnitOfWorkFactory;
    use banking_iam_application::{
        UserInsertion, UserListSortKey, UserProjectionStore, UserPublicListQuery,
        UserPublicListQueryHandler, UserReadModelFilter,
    };
    use banking_iam_domain::{UserId, UserStatus, Username};
    use jiff::Timestamp;
    use jiff_sqlx::ToSqlx;
    use sqlx::PgPool;
    use url::Url;
    use uuid::Uuid;

    use super::*;

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn lookup_and_list_preserve_creation_time_after_profile_changes(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let reader = PgUserReadModelReader::new(PgUserReadModelReaderConfig {
            picture_base_url: Url::parse("https://example.com/").unwrap(),
        });
        let id = UserId::new();
        let created_at = EventOccurredAt::from(Timestamp::new(946_684_800, 123_456_000).unwrap());
        PgUserProjectionStore
            .insert_user(
                &mut uow,
                UserInsertion {
                    id,
                    status: UserStatus::Active,
                    created_at,
                },
            )
            .await
            .unwrap();
        let username = Username::try_from("alice").unwrap();
        PgUserProjectionStore
            .update_username(&mut uow, id, &username)
            .await
            .unwrap();

        let user = reader
            .find_excluding_deleted(&mut uow, UserLookupKey::Username(username))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(user.created_at, created_at);
        let page = reader
            .list_excluding_deleted(
                &mut uow,
                UserListCriteria::default(),
                ReadModelWindowRequest::Unordered {
                    limit: ReadModelWindowSize::new(1).unwrap(),
                },
            )
            .await
            .unwrap();
        assert_eq!(page.users.len(), 1);
        assert_eq!(page.users[0].created_at, created_at);
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn public_list_windows_follow_display_order_across_a_deleted_anchor(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let handler = UserPublicListQueryHandler::new(PgUserReadModelReader::new(
            PgUserReadModelReaderConfig {
                picture_base_url: Url::parse("https://example.com/").unwrap(),
            },
        ));
        let context = RequestContext::new(
            Uuid::now_v7().into(),
            MessageId::new(),
            Principal::Anonymous,
        )
        .unwrap();
        let limit = ReadModelWindowSize::new(2).unwrap();
        let one = ReadModelWindowSize::new(1).unwrap();
        let [a, b, c, d, e] =
            [1, 2, 3, 4, 5].map(|n| UserId::try_from_uuid(Uuid::from_u128(n)).unwrap());
        // b, c and d share a timestamp across the page boundary. The other IDs are out of time order.
        let created_at = |id| {
            let micros = if id == e {
                1
            } else if id == a {
                3
            } else {
                2
            };
            Timestamp::from_microsecond(micros).unwrap()
        };
        for (id, status) in [
            (a, "active"),
            (b, "inactive"),
            (c, "active"),
            (d, "active"),
            (e, "active"),
        ] {
            sqlx::query("INSERT INTO users (id, status, created_at) VALUES ($1, $2, $3)")
                .bind(id.value())
                .bind(status)
                .bind(created_at(id).to_sqlx())
                .execute(&mut **uow.transaction_mut())
                .await
                .unwrap();
        }
        for anchor_deleted in [false, true] {
            if anchor_deleted {
                sqlx::query("UPDATE users SET status = 'deleted' WHERE id = $1")
                    .bind(c.value())
                    .execute(&mut **uow.transaction_mut())
                    .await
                    .unwrap();
            }
            use ReadModelWindowSortDirection::{Asc, Desc};
            for (key, direction, [first, second, middle, fourth, last]) in [
                (UserListSortKey::Id, Asc, [a, b, c, d, e]),
                (UserListSortKey::Id, Desc, [e, d, c, b, a]),
                (UserListSortKey::CreatedAt, Asc, [e, b, c, d, a]),
                (UserListSortKey::CreatedAt, Desc, [a, d, c, b, e]),
            ] {
                let cursor = |user_id| match key {
                    UserListSortKey::Id => UserListCursor::Id { user_id, direction },
                    UserListSortKey::CreatedAt => UserListCursor::CreatedAt {
                        created_at: created_at(user_id).into(),
                        user_id,
                        direction,
                    },
                };
                let around = if anchor_deleted {
                    vec![second, fourth, last]
                } else {
                    vec![second, middle, fourth, last]
                };
                let cases = [
                    (
                        ReadModelWindowRequest::Ordered {
                            sort: cursor(first).sort(),
                            limit,
                        },
                        vec![first, second],
                        false,
                        true,
                    ),
                    (
                        ReadModelWindowRequest::Before {
                            cursor: cursor(middle),
                            limit,
                        },
                        vec![first, second],
                        false,
                        true,
                    ),
                    (
                        ReadModelWindowRequest::After {
                            cursor: cursor(middle),
                            limit,
                        },
                        vec![fourth, last],
                        true,
                        false,
                    ),
                    (
                        ReadModelWindowRequest::Around {
                            cursor: cursor(middle),
                            before_limit: one,
                            after_limit: limit,
                        },
                        around,
                        true,
                        false,
                    ),
                    (
                        ReadModelWindowRequest::Around {
                            cursor: cursor(middle),
                            before_limit: one,
                            after_limit: one,
                        },
                        if anchor_deleted {
                            vec![second, fourth]
                        } else {
                            vec![second, middle, fourth]
                        },
                        true,
                        true,
                    ),
                    (
                        ReadModelWindowRequest::After {
                            cursor: cursor(last),
                            limit,
                        },
                        vec![],
                        true,
                        false,
                    ),
                    (
                        ReadModelWindowRequest::Before {
                            cursor: cursor(first),
                            limit,
                        },
                        vec![],
                        false,
                        true,
                    ),
                ];
                for (window, expected_ids, has_before, has_after) in cases {
                    let document = handler
                        .handle(
                            &mut uow,
                            &context,
                            UserPublicListQuery {
                                criteria: UserListCriteria::default(),
                                window,
                            },
                        )
                        .await
                        .unwrap();
                    let ids: Vec<_> = document
                        .data
                        .iter()
                        .map(|view| view.read_model.id)
                        .collect();
                    assert_eq!(ids, expected_ids);
                    assert!(
                        document
                            .data
                            .iter()
                            .all(|view| view.filter == UserReadModelFilter::Public)
                    );
                    assert!(document.included.is_empty());
                    assert_eq!(document.read_model_refs().len(), ids.len());
                    let bounds = document.meta.unwrap().window.unwrap();
                    assert_eq!(bounds.start_cursor, ids.first().copied().map(cursor));
                    assert_eq!(bounds.end_cursor, ids.last().copied().map(cursor));
                    assert_eq!(
                        (bounds.has_before, bounds.has_after),
                        (has_before, has_after)
                    );
                }
            }
        }
        let query = UserPublicListQuery {
            criteria: UserListCriteria::default(),
            window: ReadModelWindowRequest::Unordered { limit },
        };
        let unordered = handler.handle(&mut uow, &context, query).await.unwrap();
        assert_eq!(unordered.data.len(), 2);
        assert!(unordered.data.iter().all(|view| view.read_model.id != c));
        assert!(unordered.meta.is_none());
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn username_criteria_limit_results_and_window_boundaries(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let handler = UserPublicListQueryHandler::new(PgUserReadModelReader::new(
            PgUserReadModelReaderConfig {
                picture_base_url: Url::parse("https://example.com/").unwrap(),
            },
        ));
        let context = RequestContext::new(
            Uuid::now_v7().into(),
            MessageId::new(),
            Principal::Anonymous,
        )
        .unwrap();
        let id = |n| UserId::try_from_uuid(Uuid::from_u128(n)).unwrap();
        for (n, status, username) in [
            (1, "active", Some("alice_extra")),
            (2, "inactive", Some("bob")),
            (3, "active", None),
            (4, "active", Some("alice")),
            (5, "deleted", Some("gone")),
            (6, "active", Some("carol")),
            (7, "active", Some("al")),
        ] {
            sqlx::query(
                "INSERT INTO users (id, status, username, created_at) VALUES ($1, $2, $3, $4)",
            )
            .bind(id(n).value())
            .bind(status)
            .bind(username)
            .bind(Timestamp::UNIX_EPOCH.to_sqlx())
            .execute(&mut **uow.transaction_mut())
            .await
            .unwrap();
        }

        let criteria = UserListCriteria {
            usernames: Some(
                ["carol", "alice", "bob", "gone", "bob", "missing"]
                    .map(|name| Username::try_from(name).unwrap())
                    .to_vec(),
            ),
        };
        let cursor = |n| UserListCursor::Id {
            user_id: id(n),
            direction: ReadModelWindowSortDirection::Asc,
        };
        let one = ReadModelWindowSize::new(1).unwrap();
        let two = ReadModelWindowSize::new(2).unwrap();
        let all = ReadModelWindowSize::new(10).unwrap();
        let alice_only = UserListCriteria {
            usernames: Some(vec![Username::try_from("alice").unwrap()]),
        };
        for (criteria, window, expected, bounds) in [
            (
                &criteria,
                ReadModelWindowRequest::Unordered { limit: all },
                vec![2, 4, 6],
                None,
            ),
            (
                &criteria,
                ReadModelWindowRequest::Ordered {
                    sort: cursor(2).sort(),
                    limit: two,
                },
                vec![2, 4],
                Some((false, true)),
            ),
            (
                &criteria,
                ReadModelWindowRequest::Before {
                    cursor: cursor(4),
                    limit: two,
                },
                vec![2],
                Some((false, true)),
            ),
            (
                &criteria,
                ReadModelWindowRequest::After {
                    cursor: cursor(4),
                    limit: two,
                },
                vec![6],
                Some((true, false)),
            ),
            (
                &criteria,
                ReadModelWindowRequest::Around {
                    cursor: cursor(3),
                    before_limit: one,
                    after_limit: one,
                },
                vec![2, 4],
                Some((false, true)),
            ),
            (
                &alice_only,
                ReadModelWindowRequest::After {
                    cursor: cursor(4),
                    limit: one,
                },
                vec![],
                Some((true, false)),
            ),
            (
                &alice_only,
                ReadModelWindowRequest::Before {
                    cursor: cursor(4),
                    limit: one,
                },
                vec![],
                Some((false, true)),
            ),
            (
                &UserListCriteria {
                    usernames: Some(vec![]),
                },
                ReadModelWindowRequest::Ordered {
                    sort: cursor(2).sort(),
                    limit: two,
                },
                vec![],
                Some((false, false)),
            ),
        ] {
            let query = UserPublicListQuery {
                criteria: criteria.clone(),
                window,
            };
            let document = handler.handle(&mut uow, &context, query).await.unwrap();
            let mut ids: Vec<_> = document
                .data
                .iter()
                .map(|view| view.read_model.id)
                .collect();
            if bounds.is_none() {
                ids.sort_unstable();
            }
            assert_eq!(ids, expected.iter().copied().map(id).collect::<Vec<_>>());
            let window = document.meta.and_then(|meta| meta.window);
            assert_eq!(
                window,
                bounds.map(|(has_before, has_after)| ReadModelWindow {
                    start_cursor: expected.first().copied().map(cursor),
                    end_cursor: expected.last().copied().map(cursor),
                    has_before,
                    has_after,
                })
            );
        }

        // All three matches have the same created_at. Follow each returned cursor to the next page.
        let mut request = ReadModelWindowRequest::Ordered {
            sort: ReadModelWindowSort {
                key: UserListSortKey::CreatedAt,
                direction: ReadModelWindowSortDirection::Asc,
            },
            limit: one,
        };
        for n in [2, 4, 6] {
            let document = handler
                .handle(
                    &mut uow,
                    &context,
                    UserPublicListQuery {
                        criteria: criteria.clone(),
                        window: request,
                    },
                )
                .await
                .unwrap();
            assert_eq!(document.data.len(), 1);
            assert_eq!(document.data[0].read_model.id, id(n));
            let bounds = document.meta.unwrap().window.unwrap();
            assert_eq!((bounds.has_before, bounds.has_after), (n != 2, n != 6));
            request = ReadModelWindowRequest::After {
                cursor: bounds.end_cursor.unwrap(),
                limit: one,
            };
        }
    }
}
