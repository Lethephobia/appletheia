use appletheia::event_payload;

use crate::{OrganizationId, UserId};

use super::{
    OrganizationInvitationEventPayloadError, OrganizationInvitationExpiresAt,
    OrganizationInvitationIssuer,
};

/// Represents the domain events emitted by an `OrganizationInvitation` aggregate.
#[event_payload(error = OrganizationInvitationEventPayloadError)]
pub enum OrganizationInvitationEventPayload {
    Issued {
        organization_id: OrganizationId,
        invitee_id: UserId,
        issuer: OrganizationInvitationIssuer,
        expires_at: OrganizationInvitationExpiresAt,
    },
    Reissued {
        previous_issuer: OrganizationInvitationIssuer,
        issuer: OrganizationInvitationIssuer,
        expires_at: OrganizationInvitationExpiresAt,
    },
    Accepted {
        organization_id: OrganizationId,
        invitee_id: UserId,
    },
    Declined {
        organization_id: OrganizationId,
        invitee_id: UserId,
    },
    Canceled {
        organization_id: OrganizationId,
        invitee_id: UserId,
    },
}

#[cfg(test)]
mod tests {
    use appletheia::domain::EventPayload;
    use jiff::{SignedDuration, Timestamp};

    use super::{OrganizationInvitationEventPayload, OrganizationInvitationIssuer};
    use crate::{OrganizationId, UserId};

    fn expires_at() -> super::OrganizationInvitationExpiresAt {
        super::OrganizationInvitationExpiresAt::from(
            Timestamp::now() + SignedDuration::from_mins(10),
        )
    }

    #[test]
    fn returns_stable_event_names() {
        assert_eq!(
            OrganizationInvitationEventPayload::ISSUED,
            appletheia::domain::EventName::new("issued")
        );
        assert_eq!(
            OrganizationInvitationEventPayload::REISSUED,
            appletheia::domain::EventName::new("reissued")
        );
        assert_eq!(
            OrganizationInvitationEventPayload::ACCEPTED,
            appletheia::domain::EventName::new("accepted")
        );
        assert_eq!(
            OrganizationInvitationEventPayload::DECLINED,
            appletheia::domain::EventName::new("declined")
        );
        assert_eq!(
            OrganizationInvitationEventPayload::CANCELED,
            appletheia::domain::EventName::new("canceled")
        );
    }

    #[test]
    fn issued_payload_name_matches_variant() {
        let payload = OrganizationInvitationEventPayload::Issued {
            organization_id: OrganizationId::new(),
            invitee_id: UserId::new(),
            issuer: OrganizationInvitationIssuer::User(UserId::new()),
            expires_at: expires_at(),
        };

        assert_eq!(payload.name(), OrganizationInvitationEventPayload::ISSUED);
    }

    #[test]
    fn accepted_payload_name_matches_variant() {
        let payload = OrganizationInvitationEventPayload::Accepted {
            organization_id: OrganizationId::new(),
            invitee_id: UserId::new(),
        };

        assert_eq!(payload.name(), OrganizationInvitationEventPayload::ACCEPTED);
    }

    #[test]
    fn declined_payload_name_matches_variant() {
        let payload = OrganizationInvitationEventPayload::Declined {
            organization_id: OrganizationId::new(),
            invitee_id: UserId::new(),
        };

        assert_eq!(payload.name(), OrganizationInvitationEventPayload::DECLINED);
    }

    #[test]
    fn canceled_payload_name_matches_variant() {
        let payload = OrganizationInvitationEventPayload::Canceled {
            organization_id: OrganizationId::new(),
            invitee_id: UserId::new(),
        };

        assert_eq!(payload.name(), OrganizationInvitationEventPayload::CANCELED);
    }

    #[test]
    fn serializes_payload_to_json() {
        let payload = OrganizationInvitationEventPayload::Issued {
            organization_id: OrganizationId::new(),
            invitee_id: UserId::new(),
            issuer: OrganizationInvitationIssuer::User(UserId::new()),
            expires_at: expires_at(),
        };

        let value = payload
            .try_into_json_value()
            .expect("payload should serialize");

        assert_eq!(value["type"], serde_json::json!("issued"));
    }
}
