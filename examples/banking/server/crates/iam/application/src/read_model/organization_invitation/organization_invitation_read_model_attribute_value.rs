use appletheia::domain::EventOccurredAt;
use appletheia::read_model_attribute_value;
use banking_iam_domain::{OrganizationInvitationExpiresAt, OrganizationInvitationStatus};

#[read_model_attribute_value]
pub enum OrganizationInvitationReadModelAttributeValue {
    Status(OrganizationInvitationStatus),
    CreatedAt(EventOccurredAt),
    IssuedAt(EventOccurredAt),
    ExpiresAt(OrganizationInvitationExpiresAt),
    ResolvedAt(Option<EventOccurredAt>),
}
