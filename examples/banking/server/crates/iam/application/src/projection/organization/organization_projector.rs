use super::{OrganizationInsertion, OrganizationProjectionStore, OrganizationProjectorError};
use crate::read_model::OrganizationReadModel;
use appletheia::application::{
    event::{EventEnvelope, EventSelector},
    projection::{Projector, ProjectorName},
    read_model::{ReadModelChange, ReadModelRef},
};
use banking_iam_domain::{Organization, OrganizationEventPayload, OrganizationStatus};

pub struct OrganizationProjector<S>
where
    S: OrganizationProjectionStore,
{
    organization_projection_store: S,
}

impl<S> OrganizationProjector<S>
where
    S: OrganizationProjectionStore,
{
    pub fn new(organization_projection_store: S) -> Self {
        Self {
            organization_projection_store,
        }
    }
}

impl<S> Projector for OrganizationProjector<S>
where
    S: OrganizationProjectionStore,
{
    type Uow = S::Uow;
    type Error = OrganizationProjectorError;

    const NAME: ProjectorName = ProjectorName::new("organization");
    const EVENT_SELECTORS: &'static [EventSelector] = &[
        EventSelector::new::<Organization>(OrganizationEventPayload::CREATED),
        EventSelector::new::<Organization>(OrganizationEventPayload::OWNERSHIP_TRANSFERRED),
        EventSelector::new::<Organization>(OrganizationEventPayload::HANDLE_CHANGED),
        EventSelector::new::<Organization>(OrganizationEventPayload::DISPLAY_NAME_CHANGED),
        EventSelector::new::<Organization>(OrganizationEventPayload::DESCRIPTION_SET),
        EventSelector::new::<Organization>(OrganizationEventPayload::WEBSITE_URL_SET),
        EventSelector::new::<Organization>(OrganizationEventPayload::PICTURE_SET),
        EventSelector::new::<Organization>(OrganizationEventPayload::DELETED),
    ];

    async fn project(
        &self,
        uow: &mut Self::Uow,
        envelope: &EventEnvelope,
    ) -> Result<Vec<ReadModelChange>, Self::Error> {
        let event = envelope.try_to_domain_event::<Organization>()?;
        let organization_id = event.aggregate_id();
        match event.payload() {
            OrganizationEventPayload::Created {
                owner,
                handle,
                display_name,
            } => {
                self.organization_projection_store
                    .insert_organization(
                        uow,
                        OrganizationInsertion {
                            id: organization_id,
                            status: OrganizationStatus::Active,
                            created_at: event.occurred_at(),
                            owner: *owner,
                            handle: handle.clone(),
                            display_name: display_name.clone(),
                        },
                    )
                    .await?;
            }
            OrganizationEventPayload::OwnershipTransferred { owner, .. } => {
                self.organization_projection_store
                    .update_owner(uow, organization_id, *owner)
                    .await?;
            }
            OrganizationEventPayload::HandleChanged { handle } => {
                self.organization_projection_store
                    .update_handle(uow, organization_id, handle)
                    .await?;
            }
            OrganizationEventPayload::DisplayNameChanged { display_name } => {
                self.organization_projection_store
                    .update_display_name(uow, organization_id, display_name)
                    .await?;
            }
            OrganizationEventPayload::DescriptionSet { description } => {
                self.organization_projection_store
                    .update_description(uow, organization_id, description)
                    .await?;
            }
            OrganizationEventPayload::WebsiteUrlSet { website_url } => {
                self.organization_projection_store
                    .update_website_url(uow, organization_id, website_url)
                    .await?;
            }
            OrganizationEventPayload::PictureSet { picture, .. } => {
                self.organization_projection_store
                    .update_picture(uow, organization_id, picture)
                    .await?;
            }
            OrganizationEventPayload::Deleted => {
                self.organization_projection_store
                    .update_status(uow, organization_id, OrganizationStatus::Deleted)
                    .await?;
            }
        }
        Ok(vec![
            ReadModelRef::new::<OrganizationReadModel>(organization_id).into(),
        ])
    }
}
