use appletheia::application::read_model::{
    ReadModelRef, ReadModelRelationship, ReadModelRelationshipData, ReadModelRelationshipError,
    ReadModelResourceRelationship,
};
use banking_iam_domain::OrganizationOwner;

use crate::read_model::UserReadModel;

#[derive(Clone, Debug)]
pub enum OrganizationReadModelRelationship {
    Owner(OrganizationOwner),
}

impl ReadModelRelationship for OrganizationReadModelRelationship {
    fn try_into_resource_relationship(
        self,
    ) -> Result<ReadModelResourceRelationship, ReadModelRelationshipError> {
        match self {
            Self::Owner(OrganizationOwner::User(user_id)) => Ok(ReadModelResourceRelationship {
                data: ReadModelRelationshipData::ToOne(Some(ReadModelRef::new::<UserReadModel>(
                    user_id,
                ))),
            }),
        }
    }
}
