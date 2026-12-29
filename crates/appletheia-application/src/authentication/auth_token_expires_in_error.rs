use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthTokenExpiresInError {
    #[error("expires_in must be positive")]
    NonPositive,

    #[error("fractional nanoseconds must be between 0 and 999999999")]
    InvalidNanoseconds,
}
