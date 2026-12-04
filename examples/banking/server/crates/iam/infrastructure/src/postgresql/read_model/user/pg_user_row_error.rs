use banking_iam_application::UserIdentityReadModelIdError;
use banking_iam_domain::{UserBioError, UserDisplayNameError, UsernameError};
use thiserror::Error;

#[derive(Debug, Error)]
pub(super) enum PgUserRowError {
    #[error("unknown user status: {0}")]
    UnknownStatus(String),

    #[error(transparent)]
    Username(#[from] UsernameError),

    #[error(transparent)]
    DisplayName(#[from] UserDisplayNameError),

    #[error(transparent)]
    Bio(#[from] UserBioError),

    #[error("invalid picture reference")]
    Picture(#[from] serde_json::Error),

    #[error("picture base URL cannot contain path segments")]
    InvalidPictureBaseUrl,

    #[error(transparent)]
    IdentityId(#[from] UserIdentityReadModelIdError),
}
