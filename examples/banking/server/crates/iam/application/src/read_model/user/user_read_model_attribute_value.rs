use appletheia::domain::EventOccurredAt;
use appletheia::read_model_attribute_value;
use banking_iam_domain::{UserBio, UserDisplayName, UserPictureUrl, UserStatus, Username};

#[read_model_attribute_value]
pub enum UserReadModelAttributeValue {
    Status(UserStatus),
    CreatedAt(EventOccurredAt),
    Username(Option<Username>),
    DisplayName(Option<UserDisplayName>),
    Bio(Option<UserBio>),
    Picture(Option<UserPictureUrl>),
}
