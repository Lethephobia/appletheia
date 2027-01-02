use super::{
    OrganizationInvitationInsertion, OrganizationInvitationProjectionStore,
    OrganizationInvitationProjectorError,
};
use crate::read_model::OrganizationInvitationReadModel;
use appletheia::application::{
    event::{EventEnvelope, EventSelector},
    projection::{Projector, ProjectorName},
    read_model::{ReadModelChange, ReadModelRef},
};
use banking_iam_domain::{
    OrganizationInvitation, OrganizationInvitationEventPayload, OrganizationInvitationStatus,
};

pub struct OrganizationInvitationProjector<S>
where
    S: OrganizationInvitationProjectionStore,
{
    organization_invitation_projection_store: S,
}

impl<S> OrganizationInvitationProjector<S>
where
    S: OrganizationInvitationProjectionStore,
{
    pub fn new(organization_invitation_projection_store: S) -> Self {
        Self {
            organization_invitation_projection_store,
        }
    }
}

impl<S> Projector for OrganizationInvitationProjector<S>
where
    S: OrganizationInvitationProjectionStore,
{
    type Uow = S::Uow;
    type Error = OrganizationInvitationProjectorError;

    const NAME: ProjectorName = ProjectorName::new("organization_invitation");
    const EVENT_SELECTORS: &'static [EventSelector] = &[
        EventSelector::new::<OrganizationInvitation>(OrganizationInvitationEventPayload::ISSUED),
        EventSelector::new::<OrganizationInvitation>(OrganizationInvitationEventPayload::REISSUED),
        EventSelector::new::<OrganizationInvitation>(OrganizationInvitationEventPayload::ACCEPTED),
        EventSelector::new::<OrganizationInvitation>(OrganizationInvitationEventPayload::DECLINED),
        EventSelector::new::<OrganizationInvitation>(OrganizationInvitationEventPayload::CANCELED),
    ];

    async fn project(
        &self,
        uow: &mut Self::Uow,
        envelope: &EventEnvelope,
    ) -> Result<Vec<ReadModelChange>, Self::Error> {
        let event = envelope.try_to_domain_event::<OrganizationInvitation>()?;
        let organization_invitation_id = event.aggregate_id();
        match event.payload() {
            OrganizationInvitationEventPayload::Issued {
                organization_id,
                invitee_id,
                issuer,
                expires_at,
            } => {
                self.organization_invitation_projection_store
                    .insert_organization_invitation(
                        uow,
                        OrganizationInvitationInsertion {
                            id: organization_invitation_id,
                            status: OrganizationInvitationStatus::Pending,
                            created_at: event.occurred_at(),
                            issued_at: event.occurred_at(),
                            expires_at: *expires_at,
                            organization_id: *organization_id,
                            invitee_id: *invitee_id,
                            issuer: *issuer,
                        },
                    )
                    .await?;
            }
            OrganizationInvitationEventPayload::Reissued {
                issuer, expires_at, ..
            } => {
                self.organization_invitation_projection_store
                    .update_issuer_and_issued_at_and_expires_at(
                        uow,
                        organization_invitation_id,
                        *issuer,
                        event.occurred_at(),
                        *expires_at,
                    )
                    .await?;
            }
            OrganizationInvitationEventPayload::Accepted { .. } => {
                self.organization_invitation_projection_store
                    .update_status_and_resolved_at(
                        uow,
                        organization_invitation_id,
                        OrganizationInvitationStatus::Accepted,
                        event.occurred_at(),
                    )
                    .await?;
            }
            OrganizationInvitationEventPayload::Declined { .. } => {
                self.organization_invitation_projection_store
                    .update_status_and_resolved_at(
                        uow,
                        organization_invitation_id,
                        OrganizationInvitationStatus::Declined,
                        event.occurred_at(),
                    )
                    .await?;
            }
            OrganizationInvitationEventPayload::Canceled { .. } => {
                self.organization_invitation_projection_store
                    .update_status_and_resolved_at(
                        uow,
                        organization_invitation_id,
                        OrganizationInvitationStatus::Canceled,
                        event.occurred_at(),
                    )
                    .await?;
            }
        }
        Ok(vec![
            ReadModelRef::new::<OrganizationInvitationReadModel>(organization_invitation_id).into(),
        ])
    }
}
