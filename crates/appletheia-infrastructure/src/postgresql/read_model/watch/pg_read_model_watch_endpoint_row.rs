use jiff_sqlx::Timestamp;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
pub struct PgReadModelWatchEndpointRow {
    pub endpoint_id: Uuid,
    pub lease_until: Timestamp,
}
