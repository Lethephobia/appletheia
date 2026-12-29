use jiff_sqlx::Timestamp;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Clone, Debug, Eq, PartialEq, FromRow)]
pub struct PgAuthTokenRevocationCutoffRow {
    pub id: Uuid,
    pub subject_aggregate_type: String,
    pub subject_aggregate_id: Uuid,
    pub revoke_before: Timestamp,
}
