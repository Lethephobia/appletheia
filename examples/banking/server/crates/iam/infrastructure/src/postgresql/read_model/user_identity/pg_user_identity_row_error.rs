use banking_iam_application::UserIdentityReadModelIdError;
use banking_iam_domain::{UserIdentityProviderError, UserIdentitySubjectError};
use banking_shared_kernel_domain::contact::EmailError;
use thiserror::Error;

#[derive(Debug, Error)]
pub(super) enum PgUserIdentityRowError {
    #[error(transparent)]
    Id(#[from] UserIdentityReadModelIdError),

    #[error(transparent)]
    Provider(#[from] UserIdentityProviderError),

    #[error(transparent)]
    Subject(#[from] UserIdentitySubjectError),

    #[error(transparent)]
    Email(#[from] EmailError),
}
