use super::{UserIdentityInsertion, UserIdentityProjectionStore, UserIdentityProjectorError};
use crate::read_model::{UserIdentityReadModel, UserIdentityReadModelId, UserReadModel};
use appletheia::application::{
    event::{EventEnvelope, EventSelector},
    projection::{Projector, ProjectorName},
    read_model::{ReadModelChange, ReadModelRef},
};
use banking_iam_domain::{User, UserEventPayload};

pub struct UserIdentityProjector<S>
where
    S: UserIdentityProjectionStore,
{
    user_identity_projection_store: S,
}

impl<S> UserIdentityProjector<S>
where
    S: UserIdentityProjectionStore,
{
    pub fn new(user_identity_projection_store: S) -> Self {
        Self {
            user_identity_projection_store,
        }
    }
}

impl<S> Projector for UserIdentityProjector<S>
where
    S: UserIdentityProjectionStore,
{
    type Uow = S::Uow;
    type Error = UserIdentityProjectorError;

    const NAME: ProjectorName = ProjectorName::new("user_identity");
    const EVENT_SELECTORS: &'static [EventSelector] = &[
        EventSelector::new::<User>(UserEventPayload::IDENTITY_LINKED),
        EventSelector::new::<User>(UserEventPayload::IDENTITY_EMAIL_SET),
    ];

    async fn project(
        &self,
        uow: &mut Self::Uow,
        envelope: &EventEnvelope,
    ) -> Result<Vec<ReadModelChange>, Self::Error> {
        let event = envelope.try_to_domain_event::<User>()?;
        let user_id = event.aggregate_id();
        match event.payload() {
            UserEventPayload::IdentityLinked {
                provider,
                subject,
                email,
            } => {
                let id = UserIdentityReadModelId::new(user_id, provider, subject)?;
                self.user_identity_projection_store
                    .insert_identity(
                        uow,
                        UserIdentityInsertion {
                            id,
                            user_id,
                            provider: provider.clone(),
                            subject: subject.clone(),
                            email: email.clone(),
                        },
                    )
                    .await?;
                Ok(vec![
                    ReadModelRef::new::<UserIdentityReadModel>(id).into(),
                    ReadModelRef::new::<UserReadModel>(user_id).into(),
                ])
            }
            UserEventPayload::IdentityEmailSet {
                provider,
                subject,
                email,
            } => {
                let id = UserIdentityReadModelId::new(user_id, provider, subject)?;
                self.user_identity_projection_store
                    .update_identity_email(uow, id, email)
                    .await?;
                Ok(vec![ReadModelRef::new::<UserIdentityReadModel>(id).into()])
            }
            _ => Ok(Vec::new()),
        }
    }
}
