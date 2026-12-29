use httpdate::{fmt_http_date, parse_http_date};
use jiff::Timestamp;
use std::time::{Duration, SystemTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HttpResourceLastModifiedAt(Timestamp);

impl HttpResourceLastModifiedAt {
    pub fn new(value: Timestamp) -> Self {
        Self(value)
    }

    pub fn from_http_date_str(value: &str) -> Option<Self> {
        let system_time = parse_http_date(value).ok()?;
        Some(Self::new(Timestamp::try_from(system_time).ok()?))
    }

    pub fn to_http_date_string(&self) -> Option<String> {
        if self.0 < Timestamp::UNIX_EPOCH {
            return None;
        }
        let seconds = self.0.as_second() as u64;
        let system_time = SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(seconds))?;
        Some(fmt_http_date(system_time))
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }
}
