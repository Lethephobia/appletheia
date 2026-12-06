use appletheia::{
    application::read_model::{
        ReadModelWindow, ReadModelWindowRequest, ReadModelWindowSize, ReadModelWindowSortDirection,
    },
    domain::AggregateId,
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    UserListCriteria, UserListCursor, UserListSortKey, UserLookupKey, UserReadModel,
    UserReadModelPage, UserReadModelReader, UserReadModelReaderError,
};
use sqlx::{Postgres, QueryBuilder};
use url::Url;

use super::pg_user_row::PgUserRow;

pub struct PgUserReadModelReader {
    picture_base_url: Url,
}

impl PgUserReadModelReader {
    pub fn new(picture_base_url: Url) -> Self {
        Self { picture_base_url }
    }

    async fn initial_page(
        &self,
        uow: &mut PgUnitOfWork,
        mut query: QueryBuilder<Postgres>,
        direction: Option<ReadModelWindowSortDirection>,
        limit: ReadModelWindowSize,
    ) -> Result<
        (
            Vec<PgUserRow>,
            Option<ReadModelWindowSortDirection>,
            bool,
            bool,
        ),
        UserReadModelReaderError,
    > {
        query.push("SELECT * FROM visible_users");
        if let Some(direction) = direction {
            query.push(match direction {
                ReadModelWindowSortDirection::Asc => " ORDER BY id ASC",
                ReadModelWindowSortDirection::Desc => " ORDER BY id DESC",
            });
        }
        let mut rows = query
            .push(" LIMIT ")
            .push_bind(i64::from(limit.value()) + i64::from(direction.is_some()))
            .build_query_as::<PgUserRow>()
            .fetch_all(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;
        let has_after = rows.len() > limit.value() as usize;
        rows.truncate(limit.value() as usize);
        Ok((rows, direction, false, has_after))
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
            Option<ReadModelWindowSortDirection>,
            bool,
            bool,
        ),
        UserReadModelReaderError,
    > {
        let UserListCursor::Id { user_id, direction } = cursor;
        let (lower_limit, upper_limit) = match direction {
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
        let mut rows = query
            .push("(SELECT * FROM visible_users WHERE id")
            .push(lower_operator)
            .push_bind(user_id.value())
            .push(" ORDER BY id DESC LIMIT ")
            .push_bind(lower_limit.map_or(0, |limit| i64::from(limit.value())) + 1)
            .push(") UNION ALL (SELECT * FROM visible_users WHERE id")
            .push(upper_operator)
            .push_bind(user_id.value())
            .push(" ORDER BY id ASC LIMIT ")
            .push_bind(
                upper_limit.map_or(0, |limit| i64::from(limit.value())) + 1 + i64::from(is_around),
            )
            .push(") ORDER BY id ASC")
            .build_query_as::<PgUserRow>()
            .fetch_all(&mut **uow.transaction_mut())
            .await
            .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;

        let lower_end = rows.partition_point(|row| row.id < user_id);
        let upper_start = rows.partition_point(|row| row.id <= user_id);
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
        let (has_before, has_after) = match direction {
            ReadModelWindowSortDirection::Asc => (has_lower, has_upper),
            ReadModelWindowSortDirection::Desc => {
                rows.reverse();
                (has_upper, has_lower)
            }
        };
        Ok((rows, Some(direction), has_before, has_after))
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
        row.map(|row| row.try_into_read_model(&self.picture_base_url))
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
        let (rows, direction, has_before, has_after) = match window {
            ReadModelWindowRequest::Unordered { limit } => {
                self.initial_page(uow, query, None, limit).await
            }
            ReadModelWindowRequest::Ordered { sort, limit } => match sort.key {
                UserListSortKey::Id => {
                    self.initial_page(uow, query, Some(sort.direction), limit)
                        .await
                }
            },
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
        let window = direction.map(|direction| {
            let cursor = |row: &PgUserRow| UserListCursor::Id {
                user_id: row.id,
                direction,
            };
            ReadModelWindow {
                start_cursor: rows.first().map(cursor),
                end_cursor: rows.last().map(cursor),
                has_before,
                has_after,
            }
        });
        let users = rows
            .into_iter()
            .map(|row| row.try_into_read_model(&self.picture_base_url))
            .collect::<Result<_, _>>()
            .map_err(|source| UserReadModelReaderError::InvalidData(Box::new(source)))?;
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
    use uuid::Uuid;

    use super::*;

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn lookup_and_list_preserve_creation_time_after_profile_changes(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let reader = PgUserReadModelReader::new(Url::parse("https://example.com/").unwrap());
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
            Url::parse("https://example.com/").unwrap(),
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
                .bind(DateTime::UNIX_EPOCH)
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
            for direction in [
                ReadModelWindowSortDirection::Asc,
                ReadModelWindowSortDirection::Desc,
            ] {
                let [first, second, middle, fourth, last] = match direction {
                    ReadModelWindowSortDirection::Asc => [a, b, c, d, e],
                    ReadModelWindowSortDirection::Desc => [e, d, c, b, a],
                };
                let cursor = |user_id| UserListCursor::Id { user_id, direction };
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
            Url::parse("https://example.com/").unwrap(),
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
    }
}
