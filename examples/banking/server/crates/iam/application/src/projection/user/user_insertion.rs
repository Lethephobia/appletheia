use appletheia::domain::EventOccurredAt;
use banking_iam_domain::{UserId, UserStatus};

pub struct UserInsertion {
    pub id: UserId,
    pub status: UserStatus,
    pub created_at: EventOccurredAt,
}
