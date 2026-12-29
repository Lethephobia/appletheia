use jiff_sqlx::Timestamp;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct IdempotencyRow {
    pub id: Uuid,
    pub command_name: String,
    pub command_hash: String,
    pub completed_at: Option<Timestamp>,
    pub output: Option<serde_json::Value>,
}
