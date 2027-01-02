use super::{UserInsertion, UserProjectionStore, UserProjectorError};
use crate::read_model::{UserIdentityReadModelId, UserReadModel};
use appletheia::application::{
    event::{EventEnvelope, EventSelector},
    projection::{Projector, ProjectorName},
    read_model::{ReadModelChange, ReadModelRef},
};
use banking_iam_domain::{User, UserEventPayload, UserStatus};

pub struct UserProjector<S>
where
    S: UserProjectionStore,
{
    user_projection_store: S,
}

impl<S> UserProjector<S>
where
    S: UserProjectionStore,
{
    pub fn new(user_projection_store: S) -> Self {
        Self {
            user_projection_store,
        }
    }
}

impl<S> Projector for UserProjector<S>
where
    S: UserProjectionStore,
{
    type Uow = S::Uow;
    type Error = UserProjectorError;

    const NAME: ProjectorName = ProjectorName::new("user");
    const EVENT_SELECTORS: &'static [EventSelector] = &[
        EventSelector::new::<User>(UserEventPayload::CREATED),
        EventSelector::new::<User>(UserEventPayload::IDENTITY_LINKED),
        EventSelector::new::<User>(UserEventPayload::USERNAME_SET),
        EventSelector::new::<User>(UserEventPayload::DISPLAY_NAME_SET),
        EventSelector::new::<User>(UserEventPayload::BIO_SET),
        EventSelector::new::<User>(UserEventPayload::PICTURE_SET),
        EventSelector::new::<User>(UserEventPayload::ACTIVATED),
        EventSelector::new::<User>(UserEventPayload::DEACTIVATED),
        EventSelector::new::<User>(UserEventPayload::DELETED),
    ];

    async fn project(
        &self,
        uow: &mut Self::Uow,
        envelope: &EventEnvelope,
    ) -> Result<Vec<ReadModelChange>, Self::Error> {
        let event = envelope.try_to_domain_event::<User>()?;
        let user_id = event.aggregate_id();
        match event.payload() {
            UserEventPayload::Created => {
                self.user_projection_store
                    .insert_user(
                        uow,
                        UserInsertion {
                            id: user_id,
                            status: UserStatus::Active,
                            created_at: event.occurred_at(),
                        },
                    )
                    .await?;
            }
            UserEventPayload::IdentityLinked {
                provider, subject, ..
            } => {
                let identity_id = UserIdentityReadModelId::new(user_id, provider, subject)?;
                self.user_projection_store
                    .add_identity(uow, user_id, identity_id)
                    .await?;
            }
            UserEventPayload::UsernameSet { username } => {
                self.user_projection_store
                    .update_username(uow, user_id, username)
                    .await?;
            }
            UserEventPayload::DisplayNameSet { display_name } => {
                self.user_projection_store
                    .update_display_name(uow, user_id, display_name)
                    .await?;
            }
            UserEventPayload::BioSet { bio } => {
                self.user_projection_store
                    .update_bio(uow, user_id, bio)
                    .await?;
            }
            UserEventPayload::PictureSet { picture, .. } => {
                self.user_projection_store
                    .update_picture(uow, user_id, picture)
                    .await?;
            }
            UserEventPayload::Activated => {
                self.user_projection_store
                    .update_status(uow, user_id, UserStatus::Active)
                    .await?;
            }
            UserEventPayload::Deactivated => {
                self.user_projection_store
                    .update_status(uow, user_id, UserStatus::Inactive)
                    .await?;
            }
            UserEventPayload::Deleted => {
                self.user_projection_store
                    .update_status(uow, user_id, UserStatus::Deleted)
                    .await?;
            }
            _ => return Ok(Vec::new()),
        }
        Ok(vec![ReadModelRef::new::<UserReadModel>(user_id).into()])
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::{
        UserIdentityInsertion, UserIdentityProjectionStore, UserIdentityProjectionStoreError,
        UserIdentityProjector, UserIdentityReadModel, UserIdentityReadModelId,
        UserProjectionStoreError,
    };
    use appletheia::{
        application::{
            aggregate::{AggregateIdValue, AggregateTypeOwned},
            event::{EventNameOwned, EventSequence, SerializedEventPayload},
            read_model::ReadModelId,
            request_context::{CausationId, CorrelationId, MessageId, Principal, RequestContext},
            unit_of_work::{UnitOfWork, UnitOfWorkError},
        },
        domain::{
            Aggregate, AggregateId, AggregateVersion, EventId, EventOccurredAt, EventPayload,
        },
    };
    use banking_iam_domain::{
        UserBio, UserDisplayName, UserId, UserIdentityProvider, UserIdentitySubject,
        UserPictureObjectName, UserPictureRef, Username,
    };
    use banking_shared_kernel_domain::contact::Email;

    #[derive(Default)]
    struct Transaction {
        writes: Vec<(&'static str, serde_json::Value)>,
        statuses: HashMap<UserId, UserStatus>,
        identity_ids: HashMap<UserId, Vec<ReadModelId>>,
        user_identity_links: HashMap<UserId, Vec<UserIdentityReadModelId>>,
        fail: bool,
    }

    impl UnitOfWork for Transaction {
        async fn commit(self) -> Result<(), UnitOfWorkError> {
            Ok(())
        }

        async fn rollback(self) -> Result<(), UnitOfWorkError> {
            Ok(())
        }
    }

    struct Store;

    impl UserProjectionStore for Store {
        type Uow = Transaction;

        async fn insert_user(
            &self,
            uow: &mut Transaction,
            insertion: UserInsertion,
        ) -> Result<(), UserProjectionStoreError> {
            if uow.fail {
                return Err(UserProjectionStoreError::NotFound);
            }
            uow.statuses.insert(insertion.id, insertion.status);
            uow.writes.push((
                "create",
                serde_json::json!((insertion.id, insertion.created_at)),
            ));
            Ok(())
        }

        async fn add_identity(
            &self,
            uow: &mut Transaction,
            user_id: UserId,
            identity_id: UserIdentityReadModelId,
        ) -> Result<(), UserProjectionStoreError> {
            uow.user_identity_links
                .entry(user_id)
                .or_default()
                .push(identity_id);
            Ok(())
        }

        async fn update_status(
            &self,
            uow: &mut Transaction,
            user_id: UserId,
            status: UserStatus,
        ) -> Result<(), UserProjectionStoreError> {
            let stored = uow
                .statuses
                .get_mut(&user_id)
                .ok_or(UserProjectionStoreError::NotFound)?;
            *stored = status;
            Ok(())
        }

        async fn update_username(
            &self,
            uow: &mut Transaction,
            _: UserId,
            value: &Username,
        ) -> Result<(), UserProjectionStoreError> {
            uow.writes
                .push(("username", serde_json::to_value(value).unwrap()));
            Ok(())
        }

        async fn update_display_name(
            &self,
            uow: &mut Transaction,
            _: UserId,
            value: &UserDisplayName,
        ) -> Result<(), UserProjectionStoreError> {
            uow.writes
                .push(("display_name", serde_json::to_value(value).unwrap()));
            Ok(())
        }

        async fn update_bio(
            &self,
            uow: &mut Transaction,
            _: UserId,
            value: &Option<UserBio>,
        ) -> Result<(), UserProjectionStoreError> {
            uow.writes
                .push(("bio", serde_json::to_value(value).unwrap()));
            Ok(())
        }

        async fn update_picture(
            &self,
            uow: &mut Transaction,
            _: UserId,
            value: &Option<UserPictureRef>,
        ) -> Result<(), UserProjectionStoreError> {
            uow.writes
                .push(("picture", serde_json::to_value(value).unwrap()));
            Ok(())
        }
    }

    impl UserIdentityProjectionStore for Store {
        type Uow = Transaction;

        async fn insert_identity(
            &self,
            uow: &mut Transaction,
            insertion: UserIdentityInsertion,
        ) -> Result<(), UserIdentityProjectionStoreError> {
            uow.identity_ids
                .entry(insertion.user_id)
                .or_default()
                .push(ReadModelId::from(insertion.id.value()));
            uow.writes.push((
                "identity",
                serde_json::json!([insertion.provider, insertion.subject, insertion.email]),
            ));
            Ok(())
        }

        async fn update_identity_email(
            &self,
            uow: &mut Transaction,
            _: UserIdentityReadModelId,
            email: &Option<Email>,
        ) -> Result<(), UserIdentityProjectionStoreError> {
            uow.writes.push(("email", serde_json::json!(email)));
            Ok(())
        }
    }

    fn envelope(user_id: UserId, payload: UserEventPayload) -> EventEnvelope {
        let message_id = MessageId::new();
        let correlation_id = CorrelationId::from(message_id.value());
        EventEnvelope {
            event_sequence: EventSequence::try_from(1).unwrap(),
            event_id: EventId::new(),
            aggregate_type: AggregateTypeOwned::from(User::TYPE),
            aggregate_id: AggregateIdValue::from(user_id.value()),
            aggregate_version: AggregateVersion::try_from(1).unwrap(),
            event_name: EventNameOwned::from(payload.name()),
            payload: SerializedEventPayload::try_from(payload.try_into_json_value().unwrap())
                .unwrap(),
            occurred_at: EventOccurredAt::now(),
            correlation_id,
            causation_id: CausationId::from(message_id),
            context: RequestContext::new(correlation_id, message_id, Principal::System).unwrap(),
        }
    }

    #[tokio::test]
    async fn created_projects_the_original_occurrence_time() {
        let user_id = UserId::new();
        let mut created = envelope(user_id, UserEventPayload::Created);
        created.occurred_at = jiff::Timestamp::UNIX_EPOCH.into();
        let mut uow = Transaction::default();
        UserProjector::new(Store)
            .project(&mut uow, &created)
            .await
            .unwrap();
        assert_eq!(
            uow.writes,
            [("create", serde_json::json!((user_id, created.occurred_at)))]
        );
    }

    #[tokio::test]
    async fn identity_changes_notify_the_affected_resources() {
        let projector = UserIdentityProjector::new(Store);
        let mut uow = Transaction::default();
        let user_id = UserId::new();
        let provider = UserIdentityProvider::try_from("https://issuer.example").unwrap();
        let subject = UserIdentitySubject::try_from("alice").unwrap();
        let identity_id = UserIdentityReadModelId::new(user_id, &provider, &subject).unwrap();
        let identity = ReadModelRef::new::<UserIdentityReadModel>(identity_id);
        let user = ReadModelRef::new::<UserReadModel>(user_id);
        let link = envelope(
            user_id,
            UserEventPayload::IdentityLinked {
                provider: provider.clone(),
                subject: subject.clone(),
                email: None,
            },
        );
        let user_projector = UserProjector::new(Store);
        user_projector
            .project(&mut uow, &envelope(user_id, UserEventPayload::Created))
            .await
            .unwrap();
        let user_changes = user_projector.project(&mut uow, &link).await.unwrap();
        assert_eq!(user_changes, vec![ReadModelChange::from(user.clone())]);
        assert_eq!(uow.user_identity_links[&user_id], vec![identity_id]);
        let changes = projector.project(&mut uow, &link).await.unwrap();
        assert_eq!(changes, vec![identity.clone().into(), user.into()]);
        let changes = projector
            .project(
                &mut uow,
                &envelope(
                    user_id,
                    UserEventPayload::IdentityEmailSet {
                        provider,
                        subject,
                        email: Some(Email::try_from("alice@example.com").unwrap()),
                    },
                ),
            )
            .await
            .unwrap();
        assert_eq!(changes, vec![ReadModelChange::from(identity)]);
        assert_eq!(
            uow.writes.last().unwrap().1,
            serde_json::json!("alice@example.com")
        );
    }

    #[tokio::test]
    async fn user_deletion_preserves_identities_and_notifies_only_the_user() {
        let user_projector = UserProjector::new(Store);
        let identity_projector = UserIdentityProjector::new(Store);
        let mut uow = Transaction::default();
        let user_id = UserId::new();
        let other_user_id = UserId::new();
        let provider = UserIdentityProvider::try_from("example").unwrap();
        let subject = UserIdentitySubject::try_from("alice").unwrap();
        for id in [user_id, other_user_id] {
            let linked = envelope(
                id,
                UserEventPayload::IdentityLinked {
                    provider: provider.clone(),
                    subject: subject.clone(),
                    email: None,
                },
            );
            identity_projector.project(&mut uow, &linked).await.unwrap();
            user_projector
                .project(&mut uow, &envelope(id, UserEventPayload::Created))
                .await
                .unwrap();
            user_projector.project(&mut uow, &linked).await.unwrap();
        }
        let identity_ids = uow.identity_ids.clone();
        let links = uow.user_identity_links.clone();
        let changes = user_projector
            .project(&mut uow, &envelope(user_id, UserEventPayload::Deleted))
            .await
            .unwrap();
        let user = ReadModelRef::new::<UserReadModel>(user_id);
        assert_eq!(changes, vec![ReadModelChange::from(user)]);
        assert_eq!(uow.identity_ids, identity_ids);
        assert_eq!(uow.user_identity_links, links);
        assert_eq!(uow.statuses[&user_id], UserStatus::Deleted);
        assert_eq!(uow.statuses[&other_user_id], UserStatus::Active);
    }

    #[test]
    fn identity_events_have_a_separate_projector_subscription() {
        let selectors = UserIdentityProjector::<Store>::EVENT_SELECTORS;
        assert_eq!(
            selectors,
            &[
                EventSelector::new::<User>(UserEventPayload::IDENTITY_LINKED),
                EventSelector::new::<User>(UserEventPayload::IDENTITY_EMAIL_SET),
            ]
        );
        let user_selectors = UserProjector::<Store>::EVENT_SELECTORS;
        assert!(user_selectors.contains(&EventSelector::new::<User>(
            UserEventPayload::IDENTITY_LINKED
        )));
        assert!(!user_selectors.contains(&EventSelector::new::<User>(
            UserEventPayload::IDENTITY_EMAIL_SET
        )));
        assert_ne!(
            UserProjector::<Store>::NAME,
            UserIdentityProjector::<Store>::NAME
        );
    }

    #[tokio::test]
    async fn user_status_changes_are_subscribed_and_notify_the_user() {
        let projector = UserProjector::new(Store);
        let mut uow = Transaction::default();
        let user_id = UserId::new();
        let user = ReadModelRef::new::<UserReadModel>(user_id);
        for (payload, status) in [
            (UserEventPayload::Created, UserStatus::Active),
            (UserEventPayload::Deactivated, UserStatus::Inactive),
            (UserEventPayload::Activated, UserStatus::Active),
            (UserEventPayload::Deleted, UserStatus::Deleted),
        ] {
            let selector = EventSelector::new::<User>(payload.name());
            assert!(UserProjector::<Store>::EVENT_SELECTORS.contains(&selector));
            let changes = projector
                .project(&mut uow, &envelope(user_id, payload))
                .await
                .unwrap();
            assert_eq!(uow.statuses[&user_id], status);
            assert_eq!(changes, vec![ReadModelChange::from(user.clone())]);
        }
    }

    #[tokio::test]
    async fn partial_updates_preserve_picture_reference_and_clear_optional_values() {
        let projector = UserProjector::new(Store);
        let mut uow = Transaction::default();
        let id = UserId::new();
        let picture = UserPictureRef::object_name(UserPictureObjectName::try_from(
            "users/00000000-0000-0000-0000-000000000001/pictures/00000000-0000-0000-0000-000000000002"
        ).unwrap());
        let payloads = [
            UserEventPayload::UsernameSet {
                username: Username::try_from("alice").unwrap(),
            },
            UserEventPayload::DisplayNameSet {
                display_name: UserDisplayName::try_from("Alice").unwrap(),
            },
            UserEventPayload::BioSet {
                bio: Some(UserBio::try_from("Hello").unwrap()),
            },
            UserEventPayload::BioSet { bio: None },
            UserEventPayload::PictureSet {
                picture: Some(picture.clone()),
                old_picture: None,
            },
            UserEventPayload::PictureSet {
                picture: None,
                old_picture: Some(picture.clone()),
            },
        ];
        for payload in payloads {
            let changes = projector
                .project(&mut uow, &envelope(id, payload))
                .await
                .unwrap();
            assert_eq!(
                changes,
                vec![ReadModelChange::from(ReadModelRef::new::<UserReadModel>(
                    id
                ))]
            );
        }
        assert_eq!(
            uow.writes,
            vec![
                ("username", serde_json::json!("alice")),
                ("display_name", serde_json::json!("Alice")),
                ("bio", serde_json::json!("Hello")),
                ("bio", serde_json::Value::Null),
                ("picture", serde_json::to_value(picture).unwrap()),
                ("picture", serde_json::Value::Null),
            ]
        );
    }

    #[tokio::test]
    async fn decode_and_storage_errors_propagate_without_emitting_changes() {
        let projector = UserProjector::new(Store);
        let id = UserId::new();
        let mut uow = Transaction {
            fail: true,
            ..Default::default()
        };
        let mut input = envelope(id, UserEventPayload::Created);
        assert!(matches!(
            projector.project(&mut uow, &input).await,
            Err(UserProjectorError::UserProjectionStore(_))
        ));
        input.payload =
            SerializedEventPayload::try_from(serde_json::json!({"type": "unknown"})).unwrap();
        assert!(matches!(
            projector.project(&mut uow, &input).await,
            Err(UserProjectorError::EventEnvelope(_))
        ));
        assert!(uow.writes.is_empty());
    }
}
