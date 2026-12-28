use appletheia::domain::EventOccurredAt;
use appletheia::read_model_attribute_value;
use banking_iam_domain::{
    OrganizationDescription, OrganizationDisplayName, OrganizationHandle, OrganizationPictureUrl,
    OrganizationStatus, OrganizationWebsiteUrl,
};

#[read_model_attribute_value]
pub enum OrganizationReadModelAttributeValue {
    Status(OrganizationStatus),
    CreatedAt(EventOccurredAt),
    Handle(OrganizationHandle),
    DisplayName(OrganizationDisplayName),
    Description(Option<OrganizationDescription>),
    WebsiteUrl(Option<OrganizationWebsiteUrl>),
    Picture(Option<OrganizationPictureUrl>),
}
