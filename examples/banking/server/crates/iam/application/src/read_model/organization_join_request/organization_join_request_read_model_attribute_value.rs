use appletheia::domain::EventOccurredAt;
use appletheia::read_model_attribute_value;
use banking_iam_domain::OrganizationJoinRequestStatus;

#[read_model_attribute_value]
pub enum OrganizationJoinRequestReadModelAttributeValue {
    Status(OrganizationJoinRequestStatus),
    CreatedAt(EventOccurredAt),
    ResolvedAt(Option<EventOccurredAt>),
}
