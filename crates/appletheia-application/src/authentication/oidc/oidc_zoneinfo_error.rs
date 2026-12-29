#[derive(Debug, thiserror::Error)]
pub enum OidcZoneinfoError {
    #[error("invalid IANA time zone")]
    InvalidTimeZone(#[from] jiff::Error),

    #[error("the time zone has no IANA name")]
    MissingIanaName,
}
