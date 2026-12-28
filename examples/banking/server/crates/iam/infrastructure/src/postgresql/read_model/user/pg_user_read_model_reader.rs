use appletheia::{
    application::read_model::{
        ReadModelWindow, ReadModelWindowCursor, ReadModelWindowRequest, ReadModelWindowSize,
        ReadModelWindowSort, ReadModelWindowSortDirection,
    },
    domain::AggregateId,
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    UserListCriteria, UserListCursor, UserListSortKey, UserLookupKey, UserReadModel,
    UserReadModelPage, UserReadModelReader, UserReadModelReaderError,
};
use sqlx::{Postgres, QueryBuilder};

use super::{PgUserReadModelReaderConfig, pg_user_row::PgUserRow};

pub struct PgUserReadModelReader {
    config: PgUserReadModelReaderConfig,
}

impl PgUserReadModelReader {
    pub fn new(config: PgUserReadModelReaderConfig) -> Self {
        Self { config }
    }

    fn order_by(key: UserListSortKey, direction: ReadModelWindowSortDirection) -> &'static str {
        match (key, direction) {
            (UserListSortKey::Id, ReadModelWindowSortDirection::Asc) => " ORDER BY id ASC",
            (UserListSortKey::Id, ReadModelWindowSortDirection::Desc) => " ORDER BY id DESC",
            (UserListSortKey::CreatedAt, ReadModelWindowSortDirection::Asc) => {
                " ORDER BY created_at ASC, id ASC"
            }
            (UserListSortKey::CreatedAt, ReadModelWindowSortDirection::Desc) => {
                " ORDER BY created_at DESC, id DESC"
            }
        }
    }

    fn push_cursor_condition(
        query: &mut QueryBuilder<Postgres>,
        cursor: UserListCursor,
        operator: &'static str,
    ) {
        match cursor {
            UserListCursor::Id { user_id, .. } => {
                query.push("id").push(operator).push_bind(user_id.value());
            }
            UserListCursor::CreatedAt {
                created_at,
                user_id,
                ..
            } => {
                query
                    .push("(created_at, id)")
                    .push(operator)
                    .push("(")
                    .push_bind(created_at.value())
                    .push(", ")
                    .push_bind(user_id.value())
                    .push(")");
            }
        }
    }

    async fn initial_page(
        &self,
        uow: &mut PgUnitOfWork,
        mut query: QueryBuilder<Postgres>,
        sort: Option<ReadModelWindowSort<UserListSortKey>>,
        limit: ReadModelWindowSize,
    ) -> Result<
        (
            Vec<PgUserRow>,
            Option<ReadModelWindowSort<UserListSortKey>>,
            bool,
            bool,
        ),
        UserReadModelReaderError,
    > {
        query.push("SELECT * FROM visible_users");
        if let Some(order) = sort {
            query.push(Self::order_by(order.key, order.direction));
        }
        let mut rows = query
            .push(" LIMIT ")
            .push_bind(i64::from(limit.value()) + i64::from(sort.is_some()))
            .build_query_as::<PgUserRow>()
            .fetch_all(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;
        let has_after = rows.len() > limit.value() as usize;
        rows.truncate(limit.value() as usize);
        Ok((rows, sort, false, has_after))
    }

    async fn cursor_page(
        &self,
        uow: &mut PgUnitOfWork,
        mut query: QueryBuilder<Postgres>,
        cursor: UserListCursor,
        before_limit: Option<ReadModelWindowSize>,
        after_limit: Option<ReadModelWindowSize>,
    ) -> Result<
        (
            Vec<PgUserRow>,
            Option<ReadModelWindowSort<UserListSortKey>>,
            bool,
            bool,
        ),
        UserReadModelReaderError,
    > {
        let sort = cursor.sort();
        let (lower_limit, upper_limit) = match sort.direction {
            ReadModelWindowSortDirection::Asc => (before_limit, after_limit),
            ReadModelWindowSortDirection::Desc => (after_limit, before_limit),
        };
        // A one-sided request can use the anchor itself as its opposite-side lookahead.
        let (lower_operator, upper_operator) = if lower_limit.is_none() {
            (" <= ", " > ")
        } else {
            (" < ", " >= ")
        };
        // Around needs room for both the anchor and a lookahead in the upper range.
        let is_around = lower_limit.is_some() && upper_limit.is_some();
        query.push("(SELECT * FROM visible_users WHERE ");
        Self::push_cursor_condition(&mut query, cursor, lower_operator);
        query
            .push(Self::order_by(sort.key, ReadModelWindowSortDirection::Desc))
            .push(" LIMIT ")
            .push_bind(lower_limit.map_or(0, |limit| i64::from(limit.value())) + 1)
            .push(") UNION ALL (SELECT * FROM visible_users WHERE ");
        Self::push_cursor_condition(&mut query, cursor, upper_operator);
        let mut rows = query
            .push(Self::order_by(sort.key, ReadModelWindowSortDirection::Asc))
            .push(" LIMIT ")
            .push_bind(
                upper_limit.map_or(0, |limit| i64::from(limit.value())) + 1 + i64::from(is_around),
            )
            .push(")")
            .push(Self::order_by(sort.key, ReadModelWindowSortDirection::Asc))
            .build_query_as::<PgUserRow>()
            .fetch_all(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;

        let lower_end = rows.partition_point(|row| row.cmp_cursor(cursor).is_lt());
        let upper_start = rows.partition_point(|row| row.cmp_cursor(cursor).is_le());
        // Before and After exclude the anchor; Around includes it if it still exists.
        let start = match lower_limit {
            Some(limit) => lower_end.saturating_sub(limit.value() as usize),
            None => upper_start,
        };
        let end = match upper_limit {
            Some(limit) => upper_start
                .saturating_add(limit.value() as usize)
                .min(rows.len()),
            None => lower_end,
        };
        let has_lower = start > 0;
        let has_upper = end < rows.len();
        rows.truncate(end);
        rows.drain(..start);
        let (has_before, has_after) = match sort.direction {
            ReadModelWindowSortDirection::Asc => (has_lower, has_upper),
            ReadModelWindowSortDirection::Desc => {
                rows.reverse();
                (has_upper, has_lower)
            }
        };
        Ok((rows, Some(sort), has_before, has_after))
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

    async fn list_excluding_deleted(
        &self,
        uow: &mut Self::Uow,
        criteria: UserListCriteria,
        window: ReadModelWindowRequest<UserListCursor>,
    ) -> Result<UserReadModelPage, UserReadModelReaderError> {
        let mut query = QueryBuilder::<Postgres>::new(
            "WITH visible_users AS NOT MATERIALIZED (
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
        let (rows, sort, has_before, has_after) = match window {
            ReadModelWindowRequest::Unordered { limit } => {
                self.initial_page(uow, query, None, limit).await
            }
            ReadModelWindowRequest::Ordered { sort, limit } => {
                self.initial_page(uow, query, Some(sort), limit).await
            }
            ReadModelWindowRequest::Before { cursor, limit } => {
                self.cursor_page(uow, query, cursor, Some(limit), None)
                    .await
            }
            ReadModelWindowRequest::After { cursor, limit } => {
                self.cursor_page(uow, query, cursor, None, Some(limit))
                    .await
            }
            ReadModelWindowRequest::Around {
                cursor,
                before_limit,
                after_limit,
            } => {
                self.cursor_page(uow, query, cursor, Some(before_limit), Some(after_limit))
                    .await
            }
        }?;
        let users = rows
            .into_iter()
            .map(|row| row.try_into_read_model(&self.config.picture_base_url))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|source| UserReadModelReaderError::InvalidData(Box::new(source)))?;
        let window = sort.map(|order| ReadModelWindow {
            start_cursor: users.first().map(|user| user.to_cursor(order)),
            end_cursor: users.last().map(|user| user.to_cursor(order)),
            has_before,
            has_after,
        });
        Ok(UserReadModelPage { users, window })
    }
}

#[cfg(test)]
mod tests {
    use crate::PgUserProjectionStore;
    use appletheia::application::{
        query::QueryHandler,
        read_model::{ReadModelDocument, ReadModelWindowCursor},
        request_context::{MessageId, Principal, RequestContext},
        unit_of_work::UnitOfWorkFactory,
    };
    use appletheia::domain::EventOccurredAt;
    use appletheia::infrastructure::postgresql::PgUnitOfWorkFactory;
    use banking_iam_application::{
        UserProjectionStore, UserPublicListQuery, UserPublicListQueryHandler, UserReadModelFilter,
    };
    use banking_iam_domain::{UserId, UserStatus, Username};
    use chrono::DateTime;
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
        let created_at =
            EventOccurredAt::from(DateTime::from_timestamp(946_684_800, 123_456_000).unwrap());
        PgUserProjectionStore
            .insert_user(&mut uow, id, UserStatus::Active, created_at)
            .await
            .unwrap();
        let username = Username::try_from("alice").unwrap();
        PgUserProjectionStore
            .set_username(&mut uow, id, &username)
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
            DateTime::from_timestamp_micros(micros).unwrap()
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
                .bind(created_at(id))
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
            .bind(DateTime::UNIX_EPOCH)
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
