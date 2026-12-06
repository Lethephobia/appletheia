use banking_iam_domain::Username;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UserListCriteria {
    /// Matches any listed username. An omitted list matches all usernames, an empty list none.
    pub usernames: Option<Vec<Username>>,
}
