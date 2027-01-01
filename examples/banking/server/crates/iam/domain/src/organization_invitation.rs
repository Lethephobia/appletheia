mod organization_invitation_error;
mod organization_invitation_event_payload;
mod organization_invitation_event_payload_error;
mod organization_invitation_expires_at;
mod organization_invitation_id;
mod organization_invitation_issuer;
mod organization_invitation_state;
mod organization_invitation_state_error;
mod organization_invitation_status;

pub use organization_invitation_error::OrganizationInvitationError;
pub use organization_invitation_event_payload::OrganizationInvitationEventPayload;
pub use organization_invitation_event_payload_error::OrganizationInvitationEventPayloadError;
pub use organization_invitation_expires_at::OrganizationInvitationExpiresAt;
pub use organization_invitation_id::OrganizationInvitationId;
pub use organization_invitation_issuer::OrganizationInvitationIssuer;
pub use organization_invitation_state::OrganizationInvitationState;
pub use organization_invitation_state_error::OrganizationInvitationStateError;
pub use organization_invitation_status::OrganizationInvitationStatus;

use appletheia::aggregate;
use appletheia::domain::{Aggregate, AggregateApply, AggregateCore};
use banking_shared_kernel_domain::timestamps::CurrentDateTime;

use crate::{OrganizationId, UserId};

/// Represents the `OrganizationInvitation` aggregate root.
#[aggregate(type = "organization_invitation", error = OrganizationInvitationError)]
pub struct OrganizationInvitation {
    core: AggregateCore<
        OrganizationInvitationId,
        OrganizationInvitationState,
        OrganizationInvitationEventPayload,
    >,
}

impl OrganizationInvitation {
    /// Returns the organization that issued the invitation.
    pub fn organization_id(&self) -> Result<OrganizationId, OrganizationInvitationError> {
        Ok(self.state_required()?.organization_id)
    }

    /// Returns the invited user.
    pub fn invitee_id(&self) -> Result<UserId, OrganizationInvitationError> {
        Ok(self.state_required()?.invitee_id)
    }

    /// Returns who issued the invitation.
    pub fn issuer(&self) -> Result<OrganizationInvitationIssuer, OrganizationInvitationError> {
        Ok(self.state_required()?.issuer)
    }

    /// Returns the invitation expiration timestamp.
    pub fn expires_at(
        &self,
    ) -> Result<OrganizationInvitationExpiresAt, OrganizationInvitationError> {
        Ok(self.state_required()?.expires_at)
    }

    /// Returns the current invitation status.
    pub fn status(&self) -> Result<OrganizationInvitationStatus, OrganizationInvitationError> {
        Ok(self.state_required()?.status)
    }

    /// Returns whether the invitation is pending.
    pub fn is_pending(&self) -> Result<bool, OrganizationInvitationError> {
        Ok(self.state_required()?.status.is_pending())
    }

    /// Returns whether the invitation is accepted.
    pub fn is_accepted(&self) -> Result<bool, OrganizationInvitationError> {
        Ok(self.state_required()?.status.is_accepted())
    }

    /// Returns whether the invitation is declined.
    pub fn is_declined(&self) -> Result<bool, OrganizationInvitationError> {
        Ok(self.state_required()?.status.is_declined())
    }

    /// Returns whether the invitation is canceled.
    pub fn is_canceled(&self) -> Result<bool, OrganizationInvitationError> {
        Ok(self.state_required()?.status.is_canceled())
    }

    /// Returns whether the invitation is expired.
    pub fn is_expired(&self, now: CurrentDateTime) -> Result<bool, OrganizationInvitationError> {
        Ok(self.state_required()?.expires_at.is_expired(now))
    }

    /// Issues a new organization invitation.
    pub fn issue(
        &mut self,
        organization_id: OrganizationId,
        invitee_id: UserId,
        issuer: OrganizationInvitationIssuer,
        expires_at: OrganizationInvitationExpiresAt,
        now: CurrentDateTime,
    ) -> Result<(), OrganizationInvitationError> {
        if self.state().is_some() {
            return Err(OrganizationInvitationError::AlreadyIssued);
        }

        if expires_at.is_expired(now) {
            return Err(OrganizationInvitationError::Expired);
        }

        self.append_event(OrganizationInvitationEventPayload::Issued {
            organization_id,
            invitee_id,
            issuer,
            expires_at,
        })?;
        Ok(())
    }

    /// Renews an expired pending invitation without changing its ID or invitee.
    pub fn reissue(
        &mut self,
        issuer: OrganizationInvitationIssuer,
        expires_at: OrganizationInvitationExpiresAt,
        now: CurrentDateTime,
    ) -> Result<(), OrganizationInvitationError> {
        let state = self.state_required()?;
        if !state.status.is_pending() {
            return Err(OrganizationInvitationError::NotPending);
        }
        if !state.expires_at.is_expired(now) {
            return Err(OrganizationInvitationError::NotExpired);
        }
        if expires_at.is_expired(now) {
            return Err(OrganizationInvitationError::Expired);
        }

        self.append_event(OrganizationInvitationEventPayload::Reissued {
            previous_issuer: state.issuer,
            issuer,
            expires_at,
        })?;
        Ok(())
    }

    /// Accepts the invitation.
    pub fn accept(&mut self, now: CurrentDateTime) -> Result<(), OrganizationInvitationError> {
        if self.is_expired(now)? {
            return Err(OrganizationInvitationError::Expired);
        }
        if !self.state_required()?.status.is_pending() {
            return Err(OrganizationInvitationError::NotPending);
        }
        let state = self.state_required()?;
        self.append_event(OrganizationInvitationEventPayload::Accepted {
            organization_id: state.organization_id,
            invitee_id: state.invitee_id,
        })?;
        Ok(())
    }

    /// Declines the invitation.
    pub fn decline(&mut self, now: CurrentDateTime) -> Result<(), OrganizationInvitationError> {
        if self.is_expired(now)? {
            return Err(OrganizationInvitationError::Expired);
        }
        if !self.state_required()?.status.is_pending() {
            return Err(OrganizationInvitationError::NotPending);
        }
        let state = self.state_required()?;
        self.append_event(OrganizationInvitationEventPayload::Declined {
            organization_id: state.organization_id,
            invitee_id: state.invitee_id,
        })?;
        Ok(())
    }

    /// Cancels a pending invitation, including one that has expired.
    pub fn cancel(&mut self) -> Result<(), OrganizationInvitationError> {
        if !self.state_required()?.status.is_pending() {
            return Err(OrganizationInvitationError::NotPending);
        }
        let state = self.state_required()?;
        self.append_event(OrganizationInvitationEventPayload::Canceled {
            organization_id: state.organization_id,
            invitee_id: state.invitee_id,
        })?;
        Ok(())
    }
}

impl AggregateApply<OrganizationInvitationEventPayload, OrganizationInvitationError>
    for OrganizationInvitation
{
    fn apply(
        &mut self,
        payload: &OrganizationInvitationEventPayload,
    ) -> Result<(), OrganizationInvitationError> {
        match payload {
            OrganizationInvitationEventPayload::Issued {
                organization_id,
                invitee_id,
                issuer,
                expires_at,
            } => {
                self.set_state(Some(OrganizationInvitationState {
                    organization_id: *organization_id,
                    invitee_id: *invitee_id,
                    issuer: *issuer,
                    expires_at: *expires_at,
                    status: OrganizationInvitationStatus::Pending,
                }));
            }
            OrganizationInvitationEventPayload::Reissued {
                issuer, expires_at, ..
            } => {
                let state = self.state_required_mut()?;
                state.issuer = *issuer;
                state.expires_at = *expires_at;
            }
            OrganizationInvitationEventPayload::Accepted { .. } => {
                self.state_required_mut()?.status = OrganizationInvitationStatus::Accepted;
            }
            OrganizationInvitationEventPayload::Declined { .. } => {
                self.state_required_mut()?.status = OrganizationInvitationStatus::Declined;
            }
            OrganizationInvitationEventPayload::Canceled { .. } => {
                self.state_required_mut()?.status = OrganizationInvitationStatus::Canceled;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use jiff::{SignedDuration, Timestamp};

    use appletheia::domain::{Aggregate, AggregateId, EventPayload};

    use super::{
        OrganizationInvitation, OrganizationInvitationError, OrganizationInvitationEventPayload,
        OrganizationInvitationExpiresAt, OrganizationInvitationIssuer,
        OrganizationInvitationStatus,
    };
    use crate::{OrganizationId, UserId};
    use banking_shared_kernel_domain::timestamps::CurrentDateTime;

    fn organization_id() -> OrganizationId {
        OrganizationId::new()
    }

    fn user_id() -> UserId {
        UserId::new()
    }

    fn future_expires_at() -> OrganizationInvitationExpiresAt {
        OrganizationInvitationExpiresAt::from(Timestamp::now() + SignedDuration::from_mins(10))
    }

    fn past_expires_at() -> OrganizationInvitationExpiresAt {
        OrganizationInvitationExpiresAt::from(Timestamp::now() - SignedDuration::from_mins(10))
    }

    #[test]
    fn issue_initializes_state_and_records_event() {
        let organization_id = organization_id();
        let invitee_id = user_id();
        let issuer = OrganizationInvitationIssuer::User(user_id());
        let expires_at = future_expires_at();
        let mut invitation = OrganizationInvitation::new();

        invitation
            .issue(
                organization_id,
                invitee_id,
                issuer,
                expires_at,
                CurrentDateTime::new(),
            )
            .expect("issue should succeed");

        let aggregate_id = invitation.aggregate_id();
        assert!(!aggregate_id.value().is_nil());
        assert_eq!(
            invitation
                .organization_id()
                .expect("organization id should exist"),
            organization_id
        );
        assert_eq!(
            invitation.invitee_id().expect("invitee id should exist"),
            invitee_id
        );
        assert_eq!(invitation.issuer().expect("issuer should exist"), issuer);
        assert_eq!(
            invitation.expires_at().expect("expires at should exist"),
            expires_at
        );
        assert_eq!(
            invitation.status().expect("status should exist"),
            OrganizationInvitationStatus::Pending
        );
        assert_eq!(invitation.uncommitted_events().len(), 1);
        assert_eq!(
            invitation.uncommitted_events()[0].payload().name(),
            OrganizationInvitationEventPayload::ISSUED
        );
    }

    #[test]
    fn reissue_preserves_the_invitation_and_replays_the_new_issuer_and_expiration() {
        let mut invitation = OrganizationInvitation::new();
        let id = invitation.aggregate_id();
        let organization_id = organization_id();
        let invitee_id = user_id();
        let previous_issuer = OrganizationInvitationIssuer::User(user_id());
        let issuer = OrganizationInvitationIssuer::System;
        let now = CurrentDateTime::from(Timestamp::UNIX_EPOCH);
        let expires_at =
            OrganizationInvitationExpiresAt::from(now.value() + SignedDuration::from_mins(10));
        invitation
            .issue(
                organization_id,
                invitee_id,
                previous_issuer,
                now.value().into(),
                (now.value() - SignedDuration::from_mins(1)).into(),
            )
            .unwrap();
        let unique_entries = invitation.unique_entries().unwrap();

        invitation.reissue(issuer, expires_at, now).unwrap();

        assert_eq!(invitation.aggregate_id(), id);
        assert_eq!(invitation.organization_id().unwrap(), organization_id);
        assert_eq!(invitation.invitee_id().unwrap(), invitee_id);
        assert_eq!(invitation.issuer().unwrap(), issuer);
        assert_eq!(invitation.expires_at().unwrap(), expires_at);
        assert!(invitation.is_pending().unwrap());
        assert_eq!(invitation.unique_entries().unwrap(), unique_entries);
        let events = invitation.uncommitted_events();
        assert_eq!(events.len(), 2);
        assert_eq!(
            events[1].payload(),
            &OrganizationInvitationEventPayload::Reissued {
                previous_issuer,
                issuer,
                expires_at,
            }
        );
        let mut replayed = OrganizationInvitation::from_id(id);
        replayed
            .replay_events(events.iter().cloned(), None)
            .unwrap();
        assert_eq!(replayed.state(), invitation.state());
        replayed.accept(now).unwrap();
        assert!(replayed.is_accepted().unwrap());
    }

    #[test]
    fn reissue_requires_an_expired_pending_invitation_and_a_future_deadline() {
        let mut invitation = OrganizationInvitation::new();
        let issuer = OrganizationInvitationIssuer::System;
        let start = CurrentDateTime::from(Timestamp::UNIX_EPOCH);
        let deadline = CurrentDateTime::from(start.value() + SignedDuration::from_mins(1));
        let next_deadline =
            OrganizationInvitationExpiresAt::from(deadline.value() + SignedDuration::from_mins(1));
        invitation
            .issue(
                organization_id(),
                user_id(),
                issuer,
                deadline.value().into(),
                start,
            )
            .unwrap();

        assert!(matches!(
            invitation.reissue(issuer, next_deadline, start),
            Err(OrganizationInvitationError::NotExpired)
        ));
        assert!(matches!(
            invitation.reissue(issuer, deadline.value().into(), deadline),
            Err(OrganizationInvitationError::Expired)
        ));
        assert_eq!(invitation.uncommitted_events().len(), 1);

        invitation.cancel().unwrap();
        assert!(matches!(
            invitation.reissue(issuer, next_deadline, deadline),
            Err(OrganizationInvitationError::NotPending)
        ));
        assert_eq!(invitation.uncommitted_events().len(), 2);
    }

    #[test]
    fn accept_updates_status_and_records_event() {
        let organization_id = organization_id();
        let invitee_id = user_id();
        let issuer = OrganizationInvitationIssuer::User(user_id());
        let expires_at = future_expires_at();
        let mut invitation = OrganizationInvitation::new();
        invitation
            .issue(
                organization_id,
                invitee_id,
                issuer,
                expires_at,
                CurrentDateTime::new(),
            )
            .expect("issue should succeed");

        invitation
            .accept(CurrentDateTime::new())
            .expect("accept should succeed");

        assert_eq!(
            invitation.status().expect("status should exist"),
            OrganizationInvitationStatus::Accepted
        );
        assert_eq!(invitation.uncommitted_events().len(), 2);
        assert_eq!(
            invitation.uncommitted_events()[1].payload().name(),
            OrganizationInvitationEventPayload::ACCEPTED
        );
    }

    #[test]
    fn decline_updates_status_and_records_event() {
        let organization_id = organization_id();
        let invitee_id = user_id();
        let issuer = OrganizationInvitationIssuer::User(user_id());
        let expires_at = future_expires_at();
        let mut invitation = OrganizationInvitation::new();
        invitation
            .issue(
                organization_id,
                invitee_id,
                issuer,
                expires_at,
                CurrentDateTime::new(),
            )
            .expect("issue should succeed");

        invitation
            .decline(CurrentDateTime::new())
            .expect("decline should succeed");

        assert_eq!(
            invitation.status().expect("status should exist"),
            OrganizationInvitationStatus::Declined
        );
        assert_eq!(invitation.uncommitted_events().len(), 2);
        assert_eq!(
            invitation.uncommitted_events()[1].payload().name(),
            OrganizationInvitationEventPayload::DECLINED
        );
    }

    #[test]
    fn cancel_updates_status_and_records_event() {
        let organization_id = organization_id();
        let invitee_id = user_id();
        let issuer = OrganizationInvitationIssuer::User(user_id());
        let expires_at = future_expires_at();
        let mut invitation = OrganizationInvitation::new();
        invitation
            .issue(
                organization_id,
                invitee_id,
                issuer,
                expires_at,
                CurrentDateTime::new(),
            )
            .expect("issue should succeed");

        invitation.cancel().expect("cancel should succeed");

        assert_eq!(
            invitation.status().expect("status should exist"),
            OrganizationInvitationStatus::Canceled
        );
        assert_eq!(invitation.uncommitted_events().len(), 2);
        assert_eq!(
            invitation.uncommitted_events()[1].payload().name(),
            OrganizationInvitationEventPayload::CANCELED
        );
    }

    #[test]
    fn canceling_an_expired_invitation_releases_its_unique_key() {
        let mut invitation = OrganizationInvitation::new();
        let expires_at = OrganizationInvitationExpiresAt::from(Timestamp::UNIX_EPOCH);
        invitation
            .issue(
                organization_id(),
                user_id(),
                OrganizationInvitationIssuer::System,
                expires_at,
                CurrentDateTime::from(Timestamp::UNIX_EPOCH - SignedDuration::from_secs(1)),
            )
            .unwrap();

        let now = CurrentDateTime::from(expires_at.value());
        assert!(matches!(
            invitation.accept(now),
            Err(OrganizationInvitationError::Expired)
        ));
        assert!(matches!(
            invitation.decline(now),
            Err(OrganizationInvitationError::Expired)
        ));
        assert!(!invitation.unique_entries().unwrap().is_empty());

        invitation.cancel().unwrap();
        assert!(invitation.is_canceled().unwrap());
        assert!(invitation.unique_entries().unwrap().is_empty());
        assert!(matches!(
            invitation.cancel(),
            Err(OrganizationInvitationError::NotPending)
        ));
        assert_eq!(invitation.uncommitted_events().len(), 2);
    }

    #[test]
    fn expired_invitation_rejects_issue() {
        let mut invitation = OrganizationInvitation::new();

        let error = invitation
            .issue(
                organization_id(),
                user_id(),
                OrganizationInvitationIssuer::User(user_id()),
                past_expires_at(),
                CurrentDateTime::new(),
            )
            .expect_err("expired invitation should be rejected");

        assert!(matches!(error, OrganizationInvitationError::Expired));
    }

    #[test]
    fn expired_invitation_rejects_acceptance() {
        let organization_id = organization_id();
        let invitee_id = user_id();
        let issuer = OrganizationInvitationIssuer::User(user_id());
        let expires_at = past_expires_at();
        let mut invitation = OrganizationInvitation::new();

        invitation
            .append_event(OrganizationInvitationEventPayload::Issued {
                organization_id,
                invitee_id,
                issuer,
                expires_at,
            })
            .expect("setup event should succeed");

        let error = invitation
            .accept(CurrentDateTime::new())
            .expect_err("expired invitation should reject acceptance");
        assert!(matches!(error, OrganizationInvitationError::Expired));
    }

    #[test]
    fn repeated_acceptance_is_rejected() {
        let organization_id = organization_id();
        let invitee_id = user_id();
        let issuer = OrganizationInvitationIssuer::User(user_id());
        let expires_at = future_expires_at();
        let mut invitation = OrganizationInvitation::new();
        invitation
            .issue(
                organization_id,
                invitee_id,
                issuer,
                expires_at,
                CurrentDateTime::new(),
            )
            .expect("issue should succeed");
        invitation
            .accept(CurrentDateTime::new())
            .expect("accept should succeed");

        let error = invitation
            .accept(CurrentDateTime::new())
            .expect_err("second accept should fail");
        assert!(matches!(error, OrganizationInvitationError::NotPending));
    }
}
