use jiff_sqlx::Timestamp;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, FromRow)]
pub struct PgCommandExecutionRow {
    pub id: Uuid,
    pub message_id: Uuid,
    pub command_name: String,
    pub attempt_count: i64,
    pub lease_until: Option<Timestamp>,
    pub succeeded_at: Option<Timestamp>,
    pub failed_at: Option<Timestamp>,
}
