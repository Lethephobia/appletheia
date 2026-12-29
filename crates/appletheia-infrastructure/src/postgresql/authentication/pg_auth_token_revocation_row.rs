use jiff_sqlx::Timestamp;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Clone, Debug, Eq, PartialEq, FromRow)]
pub struct PgAuthTokenRevocationRow {
    pub id: Uuid,
    pub token_id: Uuid,
    pub expires_at: Timestamp,
    pub revoked_at: Timestamp,
}
