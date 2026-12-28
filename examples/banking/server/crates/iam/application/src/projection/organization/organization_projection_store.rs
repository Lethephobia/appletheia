use super::OrganizationProjectionStoreError;
use appletheia::application::unit_of_work::UnitOfWork;
use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{
    OrganizationDescription, OrganizationDisplayName, OrganizationHandle, OrganizationId,
    OrganizationOwner, OrganizationPictureRef, OrganizationStatus, OrganizationWebsiteUrl,
};

#[allow(async_fn_in_trait)]
pub trait OrganizationProjectionStore: Send + Sync {
    type Uow: UnitOfWork;

    async fn insert_organization(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        created_at: EventOccurredAt,
        owner: OrganizationOwner,
        handle: &OrganizationHandle,
        display_name: &OrganizationDisplayName,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn set_owner(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        owner: OrganizationOwner,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn set_handle(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        handle: &OrganizationHandle,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn set_display_name(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        display_name: &OrganizationDisplayName,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn set_description(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        description: &Option<OrganizationDescription>,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn set_website_url(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        website_url: &Option<OrganizationWebsiteUrl>,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn set_picture(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        picture: &Option<OrganizationPictureRef>,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn set_status(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        status: OrganizationStatus,
    ) -> Result<(), OrganizationProjectionStoreError>;
}
