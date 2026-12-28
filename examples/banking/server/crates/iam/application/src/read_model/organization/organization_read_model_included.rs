use appletheia::application::read_model::{
    ReadModelIncluded, ReadModelIncludedError, ReadModelRef, ReadModelResource, ReadModelView,
};

use crate::read_model::UserReadModel;

pub enum OrganizationReadModelIncluded {
    Owner(ReadModelView<UserReadModel>),
}

impl ReadModelIncluded for OrganizationReadModelIncluded {
    fn read_model_ref(&self) -> ReadModelRef {
        match self {
            Self::Owner(view) => view.read_model_ref(),
        }
    }

    fn try_into_resource(self) -> Result<ReadModelResource, ReadModelIncludedError> {
        match self {
            Self::Owner(view) => Ok(view.try_into_resource()?),
        }
    }
}
