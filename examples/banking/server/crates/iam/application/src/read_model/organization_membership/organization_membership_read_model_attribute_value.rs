use appletheia::domain::EventOccurredAt;
use appletheia::read_model_attribute_value;
use banking_iam_domain::OrganizationMembershipStatus;

#[read_model_attribute_value]
pub enum OrganizationMembershipReadModelAttributeValue {
    Status(OrganizationMembershipStatus),
    CreatedAt(EventOccurredAt),
}
