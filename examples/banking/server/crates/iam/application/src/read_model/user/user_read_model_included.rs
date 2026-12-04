use appletheia::application::read_model::{
    ReadModelIncluded, ReadModelIncludedError, ReadModelRef, ReadModelResource, ReadModelView,
};

use crate::read_model::UserIdentityReadModel;

pub enum UserReadModelIncluded {
    Identity(ReadModelView<UserIdentityReadModel>),
}

impl ReadModelIncluded for UserReadModelIncluded {
    fn read_model_ref(&self) -> ReadModelRef {
        match self {
            Self::Identity(view) => view.read_model_ref(),
        }
    }

    fn try_into_resource(self) -> Result<ReadModelResource, ReadModelIncludedError> {
        match self {
            Self::Identity(view) => Ok(view.try_into_resource()?),
        }
    }
}
