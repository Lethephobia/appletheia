use appletheia::application::read_model::{
    ReadModelRef, ReadModelRelationship, ReadModelRelationshipData, ReadModelRelationshipError,
    ReadModelResourceRelationship,
};
use banking_iam_domain::{OrganizationId, OrganizationInvitationIssuer, UserId};

use crate::read_model::{OrganizationReadModel, UserReadModel};

#[derive(Clone, Debug)]
pub enum OrganizationInvitationReadModelRelationship {
    Organization(OrganizationId),
    Invitee(UserId),
    Issuer(OrganizationInvitationIssuer),
}

impl ReadModelRelationship for OrganizationInvitationReadModelRelationship {
    fn try_into_resource_relationship(
        self,
    ) -> Result<ReadModelResourceRelationship, ReadModelRelationshipError> {
        let reference = match self {
            Self::Organization(id) => Some(ReadModelRef::new::<OrganizationReadModel>(id)),
            Self::Invitee(id) | Self::Issuer(OrganizationInvitationIssuer::User(id)) => {
                Some(ReadModelRef::new::<UserReadModel>(id))
            }
            Self::Issuer(OrganizationInvitationIssuer::System) => None,
        };
        Ok(ReadModelResourceRelationship {
            data: ReadModelRelationshipData::ToOne(reference),
        })
    }
}
