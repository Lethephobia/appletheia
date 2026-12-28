use appletheia::application::read_model::{
    ReadModelRef, ReadModelRelationship, ReadModelRelationshipData, ReadModelRelationshipError,
    ReadModelResourceRelationship,
};
use banking_iam_domain::{OrganizationId, UserId};

use crate::read_model::{OrganizationReadModel, UserReadModel};

#[derive(Clone, Debug)]
pub enum OrganizationMembershipReadModelRelationship {
    Organization(OrganizationId),
    User(UserId),
}

impl ReadModelRelationship for OrganizationMembershipReadModelRelationship {
    fn try_into_resource_relationship(
        self,
    ) -> Result<ReadModelResourceRelationship, ReadModelRelationshipError> {
        let reference = match self {
            Self::Organization(id) => ReadModelRef::new::<OrganizationReadModel>(id),
            Self::User(id) => ReadModelRef::new::<UserReadModel>(id),
        };
        Ok(ReadModelResourceRelationship {
            data: ReadModelRelationshipData::ToOne(Some(reference)),
        })
    }
}
