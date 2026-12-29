use std::{fmt, fmt::Display};

use banking_shared_kernel_domain::timestamps::CurrentDateTime;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Represents when an organization invitation expires.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OrganizationInvitationExpiresAt(Timestamp);

impl OrganizationInvitationExpiresAt {
    /// Creates a new expiration timestamp.
    pub fn new(value: Timestamp) -> Self {
        Self(value)
    }

    /// Returns the underlying UTC timestamp.
    pub fn value(&self) -> Timestamp {
        self.0
    }

    /// Returns whether the invitation is expired at the provided time.
    pub fn is_expired(&self, now: CurrentDateTime) -> bool {
        self.0 <= now.value()
    }
}

impl From<Timestamp> for OrganizationInvitationExpiresAt {
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<OrganizationInvitationExpiresAt> for Timestamp {
    fn from(value: OrganizationInvitationExpiresAt) -> Self {
        value.0
    }
}

impl Display for OrganizationInvitationExpiresAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}

#[cfg(test)]
mod tests {
    use banking_shared_kernel_domain::timestamps::CurrentDateTime;
    use jiff::Timestamp;

    use super::OrganizationInvitationExpiresAt;

    #[test]
    fn value_returns_inner_timestamp() {
        let timestamp = "2024-01-02T03:04:05Z".parse::<Timestamp>().unwrap();
        let expires_at = OrganizationInvitationExpiresAt::from(timestamp);

        assert_eq!(expires_at.value(), timestamp);
    }

    #[test]
    fn conversions_round_trip() {
        let timestamp = "2022-06-07T08:09:10Z".parse::<Timestamp>().unwrap();
        let expires_at: OrganizationInvitationExpiresAt = timestamp.into();
        let back_into_timestamp: Timestamp = expires_at.into();

        assert_eq!(back_into_timestamp, timestamp);
    }

    #[test]
    fn display_matches_inner_timestamp() {
        let timestamp = "2030-12-31T23:59:59Z".parse::<Timestamp>().unwrap();
        let expires_at = OrganizationInvitationExpiresAt::from(timestamp);

        assert_eq!(expires_at.to_string(), timestamp.to_string());
    }

    #[test]
    fn is_expired_compares_against_provided_time() {
        let expires_at = OrganizationInvitationExpiresAt::from(
            "2024-01-02T03:04:05Z".parse::<Timestamp>().unwrap(),
        );

        assert!(!expires_at.is_expired(CurrentDateTime::from(
            "2024-01-02T03:04:04Z".parse::<Timestamp>().unwrap(),
        )));
        assert!(expires_at.is_expired(CurrentDateTime::from(
            "2024-01-02T03:04:05Z".parse::<Timestamp>().unwrap(),
        )));
    }
}
