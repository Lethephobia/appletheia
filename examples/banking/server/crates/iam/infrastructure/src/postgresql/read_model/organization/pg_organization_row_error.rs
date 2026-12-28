use banking_iam_domain::{
    OrganizationDescriptionError, OrganizationDisplayNameError, OrganizationHandleError,
    OrganizationWebsiteUrlError,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub(super) enum PgOrganizationRowError {
    #[error("unknown organization status: {0}")]
    UnknownStatus(String),

    #[error(transparent)]
    Handle(#[from] OrganizationHandleError),

    #[error(transparent)]
    DisplayName(#[from] OrganizationDisplayNameError),

    #[error(transparent)]
    Description(#[from] OrganizationDescriptionError),

    #[error(transparent)]
    WebsiteUrl(#[from] OrganizationWebsiteUrlError),

    #[error("invalid picture reference")]
    Picture(#[from] serde_json::Error),

    #[error("picture base URL cannot contain path segments")]
    InvalidPictureBaseUrl,
}
