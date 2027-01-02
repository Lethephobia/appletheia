use super::{
    OrganizationMembershipInsertion, OrganizationMembershipProjectionStore,
    OrganizationMembershipProjectorError,
};
use crate::read_model::OrganizationMembershipReadModel;
use appletheia::application::{
    event::{EventEnvelope, EventSelector},
    projection::{Projector, ProjectorName},
    read_model::{ReadModelChange, ReadModelRef},
};
use banking_iam_domain::{
    OrganizationMembership, OrganizationMembershipEventPayload, OrganizationMembershipStatus,
};

pub struct OrganizationMembershipProjector<S>
where
    S: OrganizationMembershipProjectionStore,
{
    organization_membership_projection_store: S,
}

impl<S> OrganizationMembershipProjector<S>
where
    S: OrganizationMembershipProjectionStore,
{
    pub fn new(organization_membership_projection_store: S) -> Self {
        Self {
            organization_membership_projection_store,
        }
    }
}

impl<S> Projector for OrganizationMembershipProjector<S>
where
    S: OrganizationMembershipProjectionStore,
{
    type Uow = S::Uow;
    type Error = OrganizationMembershipProjectorError;

    const NAME: ProjectorName = ProjectorName::new("organization_membership");
    const EVENT_SELECTORS: &'static [EventSelector] = &[
        EventSelector::new::<OrganizationMembership>(OrganizationMembershipEventPayload::CREATED),
        EventSelector::new::<OrganizationMembership>(OrganizationMembershipEventPayload::DELETED),
    ];

    async fn project(
        &self,
        uow: &mut Self::Uow,
        envelope: &EventEnvelope,
    ) -> Result<Vec<ReadModelChange>, Self::Error> {
        let event = envelope.try_to_domain_event::<OrganizationMembership>()?;
        let organization_membership_id = event.aggregate_id();
        match event.payload() {
            OrganizationMembershipEventPayload::Created {
                organization_id,
                user_id,
            } => {
                self.organization_membership_projection_store
                    .insert_organization_membership(
                        uow,
                        OrganizationMembershipInsertion {
                            id: organization_membership_id,
                            status: OrganizationMembershipStatus::Active,
                            created_at: event.occurred_at(),
                            organization_id: *organization_id,
                            user_id: *user_id,
                        },
                    )
                    .await?;
            }
            OrganizationMembershipEventPayload::Deleted { .. } => {
                self.organization_membership_projection_store
                    .update_status(
                        uow,
                        organization_membership_id,
                        OrganizationMembershipStatus::Deleted,
                    )
                    .await?;
            }
        }
        Ok(vec![
            ReadModelRef::new::<OrganizationMembershipReadModel>(organization_membership_id).into(),
        ])
    }
}
