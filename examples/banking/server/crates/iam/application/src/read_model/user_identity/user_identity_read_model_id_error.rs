#[derive(Debug, thiserror::Error)]
pub enum UserIdentityReadModelIdError {
    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error("expected a version 5 UUID for a user identity")]
    InvalidVersion,
}
