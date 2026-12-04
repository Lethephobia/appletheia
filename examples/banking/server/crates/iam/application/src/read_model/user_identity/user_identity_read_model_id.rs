use std::fmt::{self, Display};
use std::sync::OnceLock;

use banking_iam_domain::{UserId, UserIdentityProvider, UserIdentitySubject};
use serde::Serialize;
use uuid::{Uuid, Variant, Version};

use super::UserIdentityReadModelIdError;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize)]
#[serde(transparent)]
pub struct UserIdentityReadModelId(Uuid);

impl UserIdentityReadModelId {
    const NAMESPACE_NAME: &str = "user-identity.iam.banking";

    pub fn new(
        user_id: UserId,
        provider: &UserIdentityProvider,
        subject: &UserIdentitySubject,
    ) -> Result<Self, UserIdentityReadModelIdError> {
        static NAMESPACE: OnceLock<Uuid> = OnceLock::new();
        let namespace = NAMESPACE
            .get_or_init(|| Uuid::new_v5(&Uuid::NAMESPACE_DNS, Self::NAMESPACE_NAME.as_bytes()));
        let name = serde_json::to_vec(&(user_id, provider.value(), subject.value()))?;
        Ok(Self(Uuid::new_v5(namespace, &name)))
    }

    pub fn value(&self) -> Uuid {
        self.0
    }
}

impl TryFrom<Uuid> for UserIdentityReadModelId {
    type Error = UserIdentityReadModelIdError;

    fn try_from(value: Uuid) -> Result<Self, Self::Error> {
        if value.get_version() != Some(Version::Sha1) || value.get_variant() != Variant::RFC4122 {
            return Err(UserIdentityReadModelIdError::InvalidVersion);
        }
        Ok(Self(value))
    }
}

impl Display for UserIdentityReadModelId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use appletheia::domain::AggregateId;
    use banking_iam_domain::{UserId, UserIdentityProvider, UserIdentitySubject};
    use uuid::uuid;

    use super::UserIdentityReadModelId;

    #[test]
    fn uuid_v5_is_stable_and_scoped_to_the_user() {
        let user_id = UserId::try_from_uuid(uuid!("0191e8b7-d4e8-7654-8abc-def012345678")).unwrap();
        let provider = UserIdentityProvider::try_from("https://issuer.example").unwrap();
        let subject = UserIdentitySubject::try_from("subject/日本語\"").unwrap();
        let id = UserIdentityReadModelId::new(user_id, &provider, &subject).unwrap();

        let expected = uuid!("d5dc58a6-0ca8-5695-99a7-100760881fef");
        assert_eq!(id.value(), expected);
        assert_eq!(UserIdentityReadModelId::try_from(expected).unwrap(), id);
        assert!(UserIdentityReadModelId::try_from(user_id.value()).is_err());
        assert_eq!(id.to_string(), expected.to_string());
        assert_eq!(serde_json::to_value(id).unwrap(), expected.to_string());
        assert_ne!(
            id,
            UserIdentityReadModelId::new(UserId::new(), &provider, &subject).unwrap()
        );
    }

    #[test]
    fn separator_characters_do_not_make_distinct_pairs_collide() {
        let user_id = UserId::new();
        let first = UserIdentityReadModelId::new(
            user_id,
            &UserIdentityProvider::try_from("a:b").unwrap(),
            &UserIdentitySubject::try_from("c").unwrap(),
        )
        .unwrap();
        let second = UserIdentityReadModelId::new(
            user_id,
            &UserIdentityProvider::try_from("a").unwrap(),
            &UserIdentitySubject::try_from("b:c").unwrap(),
        )
        .unwrap();

        assert_ne!(first, second);
    }
}
