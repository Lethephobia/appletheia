use std::fmt::{self, Display};
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use jiff::tz::{TimeZone, TimeZoneDatabase};
use serde::{Deserialize, Serialize};

use super::OidcZoneinfoError;

/// Represents the OIDC `zoneinfo` standard claim.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct OidcZoneinfo(TimeZone);

impl OidcZoneinfo {
    /// Creates an OIDC zoneinfo claim value.
    pub fn new(value: TimeZone) -> Result<Self, OidcZoneinfoError> {
        if value.iana_name().is_none() {
            return Err(OidcZoneinfoError::MissingIanaName);
        }
        Ok(Self(value))
    }

    /// Returns the claim value.
    pub fn value(&self) -> &TimeZone {
        &self.0
    }
}

impl Hash for OidcZoneinfo {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0
            .primary_iana_name()
            .or_else(|| self.0.iana_name())
            .hash(state);
    }
}

impl Display for OidcZoneinfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.iana_name().ok_or(fmt::Error)?)
    }
}

impl FromStr for OidcZoneinfo {
    type Err = OidcZoneinfoError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(TimeZoneDatabase::bundled().get(value)?)
    }
}

impl TryFrom<String> for OidcZoneinfo {
    type Error = OidcZoneinfoError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::from_str(&value)
    }
}

impl From<OidcZoneinfo> for String {
    fn from(value: OidcZoneinfo) -> Self {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_named_zones_and_rejects_unnamed_zones() {
        for name in ["Asia/Tokyo", "UTC", "America/New_York"] {
            let zone = OidcZoneinfo::from_str(name).unwrap();
            assert_eq!(zone.value().iana_name(), Some(name));
            let json = serde_json::to_string(&zone).unwrap();
            assert_eq!(serde_json::from_str::<OidcZoneinfo>(&json).unwrap(), zone);
        }
        assert!(OidcZoneinfo::new(TimeZone::unknown()).is_err());
        assert!(serde_json::from_str::<OidcZoneinfo>(r#""Invalid/Zone""#).is_err());
    }
}
