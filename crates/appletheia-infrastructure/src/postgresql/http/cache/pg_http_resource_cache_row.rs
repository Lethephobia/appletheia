use crate::http::cache::{
    HttpResourceCacheData, HttpResourceCacheEntry, HttpResourceCacheUrl, HttpResourceEntityTag,
    HttpResourceExpiresAt, HttpResourceFetchedAt, HttpResourceLastModifiedAt,
};
use jiff_sqlx::Timestamp;
use sqlx::FromRow;
use url::Url;
use uuid::Uuid;

use super::pg_http_resource_cache_row_error::PgHttpResourceCacheRowError;

#[derive(Clone, Debug, FromRow)]
pub struct PgHttpResourceCacheRow {
    pub id: Uuid,
    pub url: String,
    pub data: Vec<u8>,
    pub fetched_at: Timestamp,
    pub expires_at: Timestamp,
    pub last_modified_at: Option<Timestamp>,
    pub entity_tag: Option<String>,
}

impl PgHttpResourceCacheRow {
    pub fn try_into_entry(self) -> Result<HttpResourceCacheEntry, PgHttpResourceCacheRowError> {
        let url = Url::parse(&self.url).map_err(|_| PgHttpResourceCacheRowError::InvalidUrl)?;
        let cache_url = HttpResourceCacheUrl::new(url);

        let entry = HttpResourceCacheEntry::new(
            cache_url,
            HttpResourceCacheData::new(self.data),
            HttpResourceFetchedAt::new(self.fetched_at.to_jiff()),
            HttpResourceExpiresAt::new(self.expires_at.to_jiff()),
        )
        .with_last_modified_at(
            self.last_modified_at
                .map(|value| HttpResourceLastModifiedAt::new(value.to_jiff())),
        )
        .with_entity_tag(self.entity_tag.map(HttpResourceEntityTag::new));

        Ok(entry)
    }
}
