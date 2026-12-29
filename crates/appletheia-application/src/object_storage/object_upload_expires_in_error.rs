use thiserror::Error;

#[derive(Debug, Error)]
pub enum ObjectUploadExpiresInError {
    #[error("object storage upload expiration must be positive")]
    NonPositive,

    #[error("fractional nanoseconds must be between 0 and 999999999")]
    InvalidNanoseconds,
}
