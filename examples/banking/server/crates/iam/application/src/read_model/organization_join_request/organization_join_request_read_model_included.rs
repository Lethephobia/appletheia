use appletheia::application::read_model::{
    ReadModelIncluded, ReadModelIncludedError, ReadModelRef, ReadModelResource, ReadModelView,
};

use crate::read_model::{OrganizationReadModel, UserReadModel};

pub enum OrganizationJoinRequestReadModelIncluded {
    Organization(ReadModelView<OrganizationReadModel>),
    User(ReadModelView<UserReadModel>),
}

impl ReadModelIncluded for OrganizationJoinRequestReadModelIncluded {
    fn read_model_ref(&self) -> ReadModelRef {
        match self {
            Self::Organization(view) => view.read_model_ref(),
            Self::User(view) => view.read_model_ref(),
        }
    }

    fn try_into_resource(self) -> Result<ReadModelResource, ReadModelIncludedError> {
        match self {
            Self::Organization(view) => Ok(view.try_into_resource()?),
            Self::User(view) => Ok(view.try_into_resource()?),
        }
    }
}
