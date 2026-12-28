use std::cmp::Ordering;

use appletheia::application::read_model::{ReadModelWindowCursor, ReadModelWindowSortDirection};
use sqlx::{FromRow, Postgres, QueryBuilder, postgres::PgRow};

pub(super) trait PgWindowRow: for<'r> FromRow<'r, PgRow> + Send + Unpin {
    type SortKey: Copy;
    type Cursor: ReadModelWindowCursor<SortKey = Self::SortKey> + Copy;

    fn order_by(key: Self::SortKey, direction: ReadModelWindowSortDirection) -> &'static str;

    fn push_cursor_condition(
        query: &mut QueryBuilder<Postgres>,
        cursor: Self::Cursor,
        operator: &'static str,
    );

    fn cmp_cursor(&self, cursor: Self::Cursor) -> Ordering;
}
