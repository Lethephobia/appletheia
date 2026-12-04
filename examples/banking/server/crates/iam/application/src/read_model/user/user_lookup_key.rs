use banking_iam_domain::{UserId, Username};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UserLookupKey {
    Id(UserId),
    Username(Username),
}
