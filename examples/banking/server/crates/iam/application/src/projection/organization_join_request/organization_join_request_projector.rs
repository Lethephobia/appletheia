use super::{
    OrganizationJoinRequestInsertion, OrganizationJoinRequestProjectionStore,
    OrganizationJoinRequestProjectorError,
};
use crate::read_model::OrganizationJoinRequestReadModel;
use appletheia::application::{
    event::{EventEnvelope, EventSelector},
    projection::{Projector, ProjectorName},
    read_model::{ReadModelChange, ReadModelRef},
};
use banking_iam_domain::{
    OrganizationJoinRequest, OrganizationJoinRequestEventPayload, OrganizationJoinRequestStatus,
};

pub struct OrganizationJoinRequestProjector<S>
where
    S: OrganizationJoinRequestProjectionStore,
{
    organization_join_request_projection_store: S,
}

impl<S> OrganizationJoinRequestProjector<S>
where
    S: OrganizationJoinRequestProjectionStore,
{
    pub fn new(organization_join_request_projection_store: S) -> Self {
        Self {
            organization_join_request_projection_store,
        }
    }
}

impl<S> Projector for OrganizationJoinRequestProjector<S>
where
    S: OrganizationJoinRequestProjectionStore,
{
    type Uow = S::Uow;
    type Error = OrganizationJoinRequestProjectorError;

    const NAME: ProjectorName = ProjectorName::new("organization_join_request");
    const EVENT_SELECTORS: &'static [EventSelector] = &[
        EventSelector::new::<OrganizationJoinRequest>(
            OrganizationJoinRequestEventPayload::SUBMITTED,
        ),
        EventSelector::new::<OrganizationJoinRequest>(
            OrganizationJoinRequestEventPayload::APPROVED,
        ),
        EventSelector::new::<OrganizationJoinRequest>(
            OrganizationJoinRequestEventPayload::REJECTED,
        ),
        EventSelector::new::<OrganizationJoinRequest>(
            OrganizationJoinRequestEventPayload::CANCELED,
        ),
    ];

    async fn project(
        &self,
        uow: &mut Self::Uow,
        envelope: &EventEnvelope,
    ) -> Result<Vec<ReadModelChange>, Self::Error> {
        let event = envelope.try_to_domain_event::<OrganizationJoinRequest>()?;
        let organization_join_request_id = event.aggregate_id();
        match event.payload() {
            OrganizationJoinRequestEventPayload::Submitted {
                organization_id,
                requester_id,
            } => {
                self.organization_join_request_projection_store
                    .insert_organization_join_request(
                        uow,
                        OrganizationJoinRequestInsertion {
                            id: organization_join_request_id,
                            status: OrganizationJoinRequestStatus::Pending,
                            created_at: event.occurred_at(),
                            organization_id: *organization_id,
                            requester_id: *requester_id,
                        },
                    )
                    .await?;
            }
            OrganizationJoinRequestEventPayload::Approved { .. } => {
                self.organization_join_request_projection_store
                    .update_status_and_resolved_at(
                        uow,
                        organization_join_request_id,
                        OrganizationJoinRequestStatus::Approved,
                        event.occurred_at(),
                    )
                    .await?;
            }
            OrganizationJoinRequestEventPayload::Rejected { .. } => {
                self.organization_join_request_projection_store
                    .update_status_and_resolved_at(
                        uow,
                        organization_join_request_id,
                        OrganizationJoinRequestStatus::Rejected,
                        event.occurred_at(),
                    )
                    .await?;
            }
            OrganizationJoinRequestEventPayload::Canceled { .. } => {
                self.organization_join_request_projection_store
                    .update_status_and_resolved_at(
                        uow,
                        organization_join_request_id,
                        OrganizationJoinRequestStatus::Canceled,
                        event.occurred_at(),
                    )
                    .await?;
            }
        }
        Ok(vec![
            ReadModelRef::new::<OrganizationJoinRequestReadModel>(organization_join_request_id)
                .into(),
        ])
    }
}
