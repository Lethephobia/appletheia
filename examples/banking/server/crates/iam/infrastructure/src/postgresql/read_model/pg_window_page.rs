use appletheia::{
    application::read_model::{
        ReadModelWindowCursor, ReadModelWindowRequest, ReadModelWindowSize, ReadModelWindowSort,
        ReadModelWindowSortDirection,
    },
    infrastructure::postgresql::PgUnitOfWork,
};
use sqlx::{Postgres, QueryBuilder};

use super::pg_window_row::PgWindowRow;

pub(super) struct PgWindowPage<R>
where
    R: PgWindowRow,
{
    pub(super) rows: Vec<R>,
    pub(super) sort: Option<ReadModelWindowSort<R::SortKey>>,
    pub(super) has_before: bool,
    pub(super) has_after: bool,
}

impl<R> PgWindowPage<R>
where
    R: PgWindowRow,
{
    // The reader supplies a visible_rows CTE containing the filtered projection.
    pub(super) async fn fetch(
        uow: &mut PgUnitOfWork,
        query: QueryBuilder<Postgres>,
        window: ReadModelWindowRequest<R::Cursor>,
    ) -> Result<Self, sqlx::Error> {
        match window {
            ReadModelWindowRequest::Unordered { limit } => {
                Self::initial_page(uow, query, None, limit).await
            }
            ReadModelWindowRequest::Ordered { sort, limit } => {
                Self::initial_page(uow, query, Some(sort), limit).await
            }
            ReadModelWindowRequest::Before { cursor, limit } => {
                Self::cursor_page(uow, query, cursor, Some(limit), None).await
            }
            ReadModelWindowRequest::After { cursor, limit } => {
                Self::cursor_page(uow, query, cursor, None, Some(limit)).await
            }
            ReadModelWindowRequest::Around {
                cursor,
                before_limit,
                after_limit,
            } => Self::cursor_page(uow, query, cursor, Some(before_limit), Some(after_limit)).await,
        }
    }

    async fn initial_page(
        uow: &mut PgUnitOfWork,
        mut query: QueryBuilder<Postgres>,
        sort: Option<ReadModelWindowSort<R::SortKey>>,
        limit: ReadModelWindowSize,
    ) -> Result<Self, sqlx::Error> {
        query.push("SELECT * FROM visible_rows");
        if let Some(order) = sort {
            query.push(R::order_by(order.key, order.direction));
        }
        let mut rows = query
            .push(" LIMIT ")
            .push_bind(i64::from(limit.value()) + i64::from(sort.is_some()))
            .build_query_as::<R>()
            .fetch_all(&mut **uow.transaction_mut())
            .await?;
        let has_after = rows.len() > limit.value() as usize;
        rows.truncate(limit.value() as usize);
        Ok(Self {
            rows,
            sort,
            has_before: false,
            has_after,
        })
    }

    async fn cursor_page(
        uow: &mut PgUnitOfWork,
        mut query: QueryBuilder<Postgres>,
        cursor: R::Cursor,
        before_limit: Option<ReadModelWindowSize>,
        after_limit: Option<ReadModelWindowSize>,
    ) -> Result<Self, sqlx::Error> {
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
        query.push("(SELECT * FROM visible_rows WHERE ");
        R::push_cursor_condition(&mut query, cursor, lower_operator);
        query
            .push(R::order_by(sort.key, ReadModelWindowSortDirection::Desc))
            .push(" LIMIT ")
            .push_bind(lower_limit.map_or(0, |limit| i64::from(limit.value())) + 1)
            .push(") UNION ALL (SELECT * FROM visible_rows WHERE ");
        R::push_cursor_condition(&mut query, cursor, upper_operator);
        let mut rows = query
            .push(R::order_by(sort.key, ReadModelWindowSortDirection::Asc))
            .push(" LIMIT ")
            .push_bind(
                upper_limit.map_or(0, |limit| i64::from(limit.value())) + 1 + i64::from(is_around),
            )
            .push(")")
            .push(R::order_by(sort.key, ReadModelWindowSortDirection::Asc))
            .build_query_as::<R>()
            .fetch_all(&mut **uow.transaction_mut())
            .await?;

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
        Ok(Self {
            rows,
            sort: Some(sort),
            has_before,
            has_after,
        })
    }
}
