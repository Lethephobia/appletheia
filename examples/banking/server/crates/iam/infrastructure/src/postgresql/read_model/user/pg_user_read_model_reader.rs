use appletheia::{
    application::read_model::{
        ReadModelWindow, ReadModelWindowRequest, ReadModelWindowSize, ReadModelWindowSortDirection,
    },
    domain::AggregateId,
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    UserListCursor, UserListSortKey, UserLookupKey, UserReadModel, UserReadModelPage,
    UserReadModelReader, UserReadModelReaderError,
};
use sqlx::{Postgres, QueryBuilder};
use url::Url;

use super::pg_user_row::PgUserRow;

pub struct PgUserReadModelReader {
    picture_base_url: Url,
}

impl PgUserReadModelReader {
    const SELECT_USERS: &str =
        "SELECT id, status, username, display_name, bio, picture, identity_ids
         FROM users WHERE status <> 'deleted'";

    pub fn new(picture_base_url: Url) -> Self {
        Self { picture_base_url }
    }

    async fn initial_page(
        &self,
        uow: &mut PgUnitOfWork,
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
        let mut query = QueryBuilder::<Postgres>::new(Self::SELECT_USERS);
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
        cursor: UserListCursor,
        before_limit: u32,
        after_limit: u32,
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
        // Read both sides and the optional anchor in one snapshot, with one lookahead per side.
        let mut rows = sqlx::query_as::<_, PgUserRow>(
            "WITH visible_users AS NOT MATERIALIZED (
                 SELECT id, status, username, display_name, bio, picture, identity_ids
                 FROM users WHERE status <> 'deleted'
             )
             (SELECT * FROM visible_users WHERE id < $1 ORDER BY id DESC LIMIT $2)
             UNION ALL
             SELECT * FROM visible_users WHERE id = $1
             UNION ALL
             (SELECT * FROM visible_users WHERE id > $1 ORDER BY id ASC LIMIT $3)
             ORDER BY id ASC",
        )
        .bind(user_id.value())
        .bind(i64::from(lower_limit) + 1)
        .bind(i64::from(upper_limit) + 1)
        .fetch_all(&mut **uow.transaction_mut())
        .await
        .map_err(|source| UserReadModelReaderError::Persistence(Box::new(source)))?;

        let lower_end = rows.partition_point(|row| row.id < user_id);
        let upper_start = rows.partition_point(|row| row.id <= user_id);
        // Before and After exclude the anchor; Around includes it if it still exists.
        let start = if lower_limit == 0 {
            upper_start
        } else {
            lower_end.saturating_sub(lower_limit as usize)
        };
        let end = if upper_limit == 0 {
            lower_end
        } else {
            upper_start
                .saturating_add(upper_limit as usize)
                .min(rows.len())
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
        let mut query = QueryBuilder::<Postgres>::new(Self::SELECT_USERS);
        query.push(" AND ");
        match &lookup_key {
            UserLookupKey::Id(id) => query.push("id = ").push_bind(id.value()),
            UserLookupKey::Username(username) => {
                query.push("username = ").push_bind(username.value())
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
        window: ReadModelWindowRequest<UserListCursor>,
    ) -> Result<UserReadModelPage, UserReadModelReaderError> {
        let (rows, direction, has_before, has_after) = match window {
            ReadModelWindowRequest::Unordered { limit } => {
                self.initial_page(uow, None, limit).await
            }
            ReadModelWindowRequest::Ordered { sort, limit } => match sort.key {
                UserListSortKey::Id => self.initial_page(uow, Some(sort.direction), limit).await,
            },
            ReadModelWindowRequest::Before { cursor, limit } => {
                self.cursor_page(uow, cursor, limit.value(), 0).await
            }
            ReadModelWindowRequest::After { cursor, limit } => {
                self.cursor_page(uow, cursor, 0, limit.value()).await
            }
            ReadModelWindowRequest::Around {
                cursor,
                before_limit,
                after_limit,
            } => {
                self.cursor_page(uow, cursor, before_limit.value(), after_limit.value())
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
    use appletheia::application::{
        query::QueryHandler,
        read_model::{ReadModelDocument, ReadModelWindowCursor},
        request_context::{MessageId, Principal, RequestContext},
        unit_of_work::UnitOfWorkFactory,
    };
    use appletheia::infrastructure::postgresql::PgUnitOfWorkFactory;
    use banking_iam_application::{
        UserPublicListQuery, UserPublicListQueryHandler, UserReadModelFilter,
    };
    use banking_iam_domain::UserId;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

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
            sqlx::query("INSERT INTO users (id, status) VALUES ($1, $2)")
                .bind(id.value())
                .bind(status)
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
                        .handle(&mut uow, &context, UserPublicListQuery { window })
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
            window: ReadModelWindowRequest::Unordered { limit },
        };
        let unordered = handler.handle(&mut uow, &context, query).await.unwrap();
        assert_eq!(unordered.data.len(), 2);
        assert!(unordered.data.iter().all(|view| view.read_model.id != c));
        assert!(unordered.meta.is_none());
    }
}
