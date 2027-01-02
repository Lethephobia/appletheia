use super::{OrganizationInsertion, OrganizationProjectionStoreError};
use appletheia::application::unit_of_work::UnitOfWork;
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
        insertion: OrganizationInsertion,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn update_owner(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        owner: OrganizationOwner,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn update_handle(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        handle: &OrganizationHandle,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn update_display_name(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        display_name: &OrganizationDisplayName,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn update_description(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        description: &Option<OrganizationDescription>,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn update_website_url(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        website_url: &Option<OrganizationWebsiteUrl>,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn update_picture(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        picture: &Option<OrganizationPictureRef>,
    ) -> Result<(), OrganizationProjectionStoreError>;

    async fn update_status(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        status: OrganizationStatus,
    ) -> Result<(), OrganizationProjectionStoreError>;
}
