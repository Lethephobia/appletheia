use crate::read_model::ReadModelChange;
use std::error::Error;

use crate::event::{EventEnvelope, EventEnvelopeError, EventSelector};
use crate::unit_of_work::UnitOfWork;

use super::ProjectorName;

/// Updates stored query data for the declared event selectors.
#[allow(async_fn_in_trait)]
pub trait Projector: Send + Sync {
    type Uow: UnitOfWork;
    type Error: Error + From<EventEnvelopeError> + Send + Sync + 'static;

    const NAME: ProjectorName;
    const EVENT_SELECTORS: &'static [EventSelector];

    /// Returns the resources that need to be queried again after these writes commit.
    /// Return an empty collection when no watched resource changed.
    async fn project(
        &self,
        uow: &mut Self::Uow,
        event: &EventEnvelope,
    ) -> Result<Vec<ReadModelChange>, Self::Error>;
}

#[cfg(test)]
mod tests {
    mod counter {
        use appletheia_domain::{
            Aggregate, AggregateApply, AggregateCore, AggregateError, AggregateId, AggregateState,
            AggregateStateError, AggregateType, EventName, EventPayload, ReferenceIndexes,
            UniqueConstraints,
        };
        use serde::{Deserialize, Serialize};
        use std::fmt::{self, Display};
        use thiserror::Error;
        use uuid::Uuid;

        #[derive(Debug, Error)]
        pub(super) enum CounterIdError {
            #[error("nil uuid is not allowed")]
            NilUuid,
        }

        #[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub(super) struct CounterId(Uuid);

        impl AggregateId for CounterId {
            type Error = CounterIdError;

            fn new() -> Self {
                Self(Uuid::now_v7())
            }

            fn value(&self) -> Uuid {
                self.0
            }

            fn try_from_uuid(value: Uuid) -> Result<Self, Self::Error> {
                if value.is_nil() {
                    return Err(CounterIdError::NilUuid);
                }

                Ok(Self(value))
            }
        }

        impl Display for CounterId {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                Display::fmt(&self.0, f)
            }
        }

        #[derive(Debug, Error)]
        pub(super) enum CounterStateError {
            #[error(transparent)]
            AggregateState(#[from] AggregateStateError),
        }

        #[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
        pub(super) struct CounterState {
            id: CounterId,
        }

        impl UniqueConstraints<CounterStateError> for CounterState {}

        impl ReferenceIndexes<CounterStateError> for CounterState {}

        impl AggregateState for CounterState {
            type Error = CounterStateError;
        }

        #[derive(Debug, Error)]
        pub(super) enum CounterEventPayloadError {
            #[error(transparent)]
            Serde(#[from] serde_json::Error),
        }

        #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "type", content = "data", rename_all = "snake_case")]
        pub(super) enum CounterEventPayload {
            Opened,
        }

        impl EventPayload for CounterEventPayload {
            type Error = CounterEventPayloadError;

            fn name(&self) -> EventName {
                match self {
                    Self::Opened => EventName::new("opened"),
                }
            }
        }

        #[derive(Debug, Error)]
        pub(super) enum CounterError {
            #[error(transparent)]
            Aggregate(#[from] AggregateError<CounterId>),

            #[error(transparent)]
            State(#[from] CounterStateError),
        }

        #[derive(Clone, Debug, Default)]
        pub(super) struct Counter {
            core: AggregateCore<CounterId, CounterState, CounterEventPayload>,
        }

        impl AggregateApply<CounterEventPayload, CounterError> for Counter {
            fn apply(&mut self, payload: &CounterEventPayload) -> Result<(), CounterError> {
                match payload {
                    CounterEventPayload::Opened => {
                        self.set_state(Some(CounterState {
                            id: CounterId::try_from_uuid(Uuid::now_v7())
                                .expect("generated uuid should be valid"),
                        }));
                    }
                }

                Ok(())
            }
        }

        impl Aggregate for Counter {
            type Id = CounterId;
            type State = CounterState;
            type EventPayload = CounterEventPayload;
            type Error = CounterError;

            const TYPE: AggregateType = AggregateType::new("counter");

            fn new() -> Self {
                Self {
                    core: AggregateCore::new(),
                }
            }

            fn from_id(id: Self::Id) -> Self {
                Self {
                    core: AggregateCore::from_id(id),
                }
            }

            fn core(&self) -> &AggregateCore<Self::Id, Self::State, Self::EventPayload> {
                &self.core
            }

            fn core_mut(
                &mut self,
            ) -> &mut AggregateCore<Self::Id, Self::State, Self::EventPayload> {
                &mut self.core
            }
        }
    }

    use super::super::*;
    use super::*;
    use crate::event::{EventFeedBatchSize, EventFeedReader, EventFeedReaderError};
    use crate::messaging::Subscription;
    use crate::messaging::{
        Consumer, ConsumerError, ConsumerGroup, Delivery, DeliveryError, Subscriber,
        SubscriberError,
    };
    use crate::outbox::read_model_change::{
        ReadModelChangeOutboxEnqueueError, ReadModelChangeOutboxEnqueuer,
    };
    use crate::read_model::{ReadModelChangeEnvelope, ReadModelRef};
    use crate::{
        aggregate::{AggregateIdValue, AggregateTypeOwned},
        event::{EventEnvelopeError, EventNameOwned, EventSequence, SerializedEventPayload},
        request_context::{CausationId, CorrelationId, MessageId, Principal, RequestContext},
        unit_of_work::{UnitOfWorkError, UnitOfWorkFactory, UnitOfWorkFactoryError},
    };
    use appletheia_domain::{
        Aggregate, AggregateVersion, EventId, EventName, EventOccurredAt, EventPayload,
    };
    use counter::{Counter, CounterEventPayload};
    use std::num::NonZeroU32;
    use std::{
        collections::HashSet,
        sync::atomic::{AtomicUsize, Ordering},
        sync::{Arc, Mutex},
    };
    use uuid::Uuid;

    #[derive(Debug, thiserror::Error)]
    enum HandlerError {
        #[error(transparent)]
        EventEnvelope(#[from] EventEnvelopeError),

        #[error("write rejected")]
        Rejected,
    }

    #[derive(Clone, Default)]
    struct Database {
        processed: HashSet<(ProjectorNameOwned, EventId)>,
        writes: usize,
        checkpoint: Option<EventSequence>,
        changes: Vec<ReadModelChangeEnvelope>,
    }

    struct Transaction {
        database: Arc<Mutex<Database>>,
        pending: Database,
    }

    impl UnitOfWork for Transaction {
        async fn commit(self) -> Result<(), UnitOfWorkError> {
            *self.database.lock().unwrap() = self.pending;
            Ok(())
        }

        async fn rollback(self) -> Result<(), UnitOfWorkError> {
            Ok(())
        }
    }

    #[derive(Clone, Default)]
    struct Factory(Arc<Mutex<Database>>);

    impl UnitOfWorkFactory for Factory {
        type Uow = Transaction;

        async fn begin(&self) -> Result<Transaction, UnitOfWorkFactoryError> {
            Ok(Transaction {
                database: self.0.clone(),
                pending: self.0.lock().unwrap().clone(),
            })
        }
    }

    struct ChangeEnqueuer {
        reject: bool,
    }

    impl ReadModelChangeOutboxEnqueuer for ChangeEnqueuer {
        type Uow = Transaction;

        async fn enqueue(
            &self,
            uow: &mut Transaction,
            change: &ReadModelChangeEnvelope,
        ) -> Result<(), ReadModelChangeOutboxEnqueueError> {
            uow.pending.changes.push(change.clone());
            if self.reject {
                return Err(ReadModelChangeOutboxEnqueueError::Persistence(Box::new(
                    std::io::Error::other("enqueue rejected"),
                )));
            }
            Ok(())
        }
    }

    struct ProcessedStore;

    impl ProjectorProcessedEventStore for ProcessedStore {
        type Uow = Transaction;

        async fn are_all_processed(
            &self,
            uow: &mut Transaction,
            name: ProjectorNameOwned,
            ids: &[EventId],
        ) -> Result<bool, ProjectorProcessedEventStoreError> {
            Ok(ids
                .iter()
                .all(|id| uow.pending.processed.contains(&(name.clone(), *id))))
        }

        async fn is_processed(
            &self,
            uow: &mut Transaction,
            name: ProjectorNameOwned,
            id: EventId,
        ) -> Result<bool, ProjectorProcessedEventStoreError> {
            Ok(uow.pending.processed.contains(&(name, id)))
        }

        async fn mark_processed(
            &self,
            uow: &mut Transaction,
            name: ProjectorNameOwned,
            id: EventId,
        ) -> Result<bool, ProjectorProcessedEventStoreError> {
            Ok(uow.pending.processed.insert((name, id)))
        }

        async fn reset(
            &self,
            uow: &mut Transaction,
            name: ProjectorNameOwned,
        ) -> Result<(), ProjectorProcessedEventStoreError> {
            uow.pending.processed.retain(|(stored, _)| stored != &name);
            Ok(())
        }
    }

    struct Store {
        calls: AtomicUsize,
    }

    impl Store {
        async fn write(&self, uow: &mut Transaction) {
            tokio::task::yield_now().await;
            self.calls.fetch_add(1, Ordering::SeqCst);
            uow.pending.writes += 1;
        }
    }

    struct CounterProjector<'a> {
        store: &'a Store,
        reject: bool,
    }

    impl Projector for CounterProjector<'_> {
        type Uow = Transaction;
        type Error = HandlerError;

        const NAME: ProjectorName = ProjectorName::new("counter");
        const EVENT_SELECTORS: &'static [EventSelector] =
            &[EventSelector::new::<Counter>(EventName::new("opened"))];

        async fn project(
            &self,
            uow: &mut Self::Uow,
            envelope: &EventEnvelope,
        ) -> Result<Vec<ReadModelChange>, Self::Error> {
            let event = envelope.try_to_domain_event::<Counter>()?;
            assert!(matches!(event.payload(), CounterEventPayload::Opened));
            self.store.write(uow).await;
            if self.reject {
                return Err(HandlerError::Rejected);
            }
            Ok(vec![ReadModelChange::new(ReadModelRef {
                read_model_type: "counters".parse().unwrap(),
                id: envelope.aggregate_id.to_string().into(),
            })])
        }
    }

    fn event() -> EventEnvelope {
        let message_id = MessageId::new();
        let correlation_id = CorrelationId::from(message_id.value());
        let payload = CounterEventPayload::Opened;
        EventEnvelope {
            event_sequence: EventSequence::try_from(1).unwrap(),
            event_id: EventId::new(),
            aggregate_type: AggregateTypeOwned::from(Counter::TYPE),
            aggregate_id: AggregateIdValue::from(Uuid::now_v7()),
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
    async fn projection_commits_once_and_skips_unmatched_events() {
        let store = Store {
            calls: AtomicUsize::new(0),
        };
        let projector = CounterProjector {
            store: &store,
            reject: false,
        };
        let input = event();
        assert_eq!(
            CounterProjector::EVENT_SELECTORS,
            vec![EventSelector::new::<Counter>(EventName::new("opened"))]
        );
        assert_eq!(store.calls.load(Ordering::SeqCst), 0);
        let factory = Factory::default();
        let runner = DefaultProjectorRunner::new(
            ProcessedStore,
            ChangeEnqueuer { reject: false },
            factory.clone(),
        );
        assert_eq!(
            runner.project(&projector, &input).await.unwrap(),
            ProjectorRunReport::Applied
        );
        assert_eq!(
            runner.project(&projector, &input).await.unwrap(),
            ProjectorRunReport::SkippedAlreadyProcessed
        );
        let mut unmatched = event();
        unmatched.event_name = EventNameOwned::from(EventName::new("other"));
        assert_eq!(
            runner.project(&projector, &unmatched).await.unwrap(),
            ProjectorRunReport::SkippedNotSubscribed
        );
        let db = factory.0.lock().unwrap();
        assert_eq!(db.changes.len(), 1);
        assert_eq!(db.changes[0].source_event_id, input.event_id);
        assert_eq!(
            db.changes[0].change.read_model_ref().id.value(),
            input.aggregate_id.to_string()
        );
        assert_eq!(db.writes, 1);
        assert_eq!(db.processed.len(), 1);
        assert_eq!(store.calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn handler_and_decode_errors_roll_back_processed_records_and_writes() {
        let store = Store {
            calls: AtomicUsize::new(0),
        };
        let projector = CounterProjector {
            store: &store,
            reject: true,
        };
        let factory = Factory::default();
        let runner = DefaultProjectorRunner::new(
            ProcessedStore,
            ChangeEnqueuer { reject: false },
            factory.clone(),
        );
        assert!(matches!(
            runner.project(&projector, &event()).await,
            Err(ProjectorRunnerError::Projection(_))
        ));
        let mut invalid = event();
        invalid.payload =
            SerializedEventPayload::try_from(serde_json::json!({"type": "unknown"})).unwrap();
        let error = runner.project(&projector, &invalid).await.unwrap_err();
        let ProjectorRunnerError::Projection(source) = error else {
            panic!("unexpected error")
        };
        assert!(matches!(
            source.downcast_ref::<HandlerError>(),
            Some(HandlerError::EventEnvelope(_))
        ));
        let db = factory.0.lock().unwrap();
        assert!(db.changes.is_empty());
        assert_eq!(db.writes, 0);
        assert!(db.processed.is_empty());
        assert_eq!(store.calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn enqueue_failure_rolls_back_projection_and_processed_marker() {
        let store = Store {
            calls: AtomicUsize::new(0),
        };
        let projector = CounterProjector {
            store: &store,
            reject: false,
        };
        let factory = Factory::default();
        let runner = DefaultProjectorRunner::new(
            ProcessedStore,
            ChangeEnqueuer { reject: true },
            factory.clone(),
        );
        assert!(matches!(
            runner.project(&projector, &event()).await,
            Err(ProjectorRunnerError::ReadModelChangeOutboxEnqueue(_))
        ));
        let db = factory.0.lock().unwrap();
        assert_eq!(db.writes, 0);
        assert!(db.processed.is_empty());
        assert!(db.changes.is_empty());
    }

    struct EmptyProjector;

    impl Projector for EmptyProjector {
        type Uow = Transaction;
        type Error = HandlerError;

        const NAME: ProjectorName = ProjectorName::new("empty");
        const EVENT_SELECTORS: &'static [EventSelector] = CounterProjector::EVENT_SELECTORS;

        async fn project(
            &self,
            _uow: &mut Transaction,
            _event: &EventEnvelope,
        ) -> Result<Vec<ReadModelChange>, HandlerError> {
            Ok(Vec::new())
        }
    }

    #[tokio::test]
    async fn empty_changes_commit_without_calling_enqueuer() {
        let factory = Factory::default();
        let runner = DefaultProjectorRunner::new(
            ProcessedStore,
            ChangeEnqueuer { reject: true },
            factory.clone(),
        );
        assert_eq!(
            runner.project(&EmptyProjector, &event()).await.unwrap(),
            ProjectorRunReport::Applied
        );
        let db = factory.0.lock().unwrap();
        assert_eq!(db.processed.len(), 1);
        assert!(db.changes.is_empty());
    }

    struct Feed(Vec<EventEnvelope>);

    impl EventFeedReader for Feed {
        type Uow = Transaction;

        async fn read_after(
            &self,
            _uow: &mut Transaction,
            after: Option<EventSequence>,
            _limit: EventFeedBatchSize,
            subscription: Subscription<'_, EventSelector>,
        ) -> Result<Vec<EventEnvelope>, EventFeedReaderError> {
            Ok(self
                .0
                .iter()
                .filter(|event| {
                    after.is_none_or(|sequence| event.event_sequence > sequence)
                        && subscription.matches(*event)
                })
                .cloned()
                .collect())
        }
    }

    struct Checkpoints;

    impl ProjectionCheckpointStore for Checkpoints {
        type Uow = Transaction;

        async fn load(
            &self,
            uow: &mut Transaction,
            _name: ProjectorNameOwned,
        ) -> Result<Option<EventSequence>, ProjectionCheckpointStoreError> {
            Ok(uow.pending.checkpoint)
        }

        async fn save(
            &self,
            uow: &mut Transaction,
            _name: ProjectorNameOwned,
            sequence: EventSequence,
        ) -> Result<(), ProjectionCheckpointStoreError> {
            uow.pending.checkpoint = Some(sequence);
            Ok(())
        }

        async fn reset(
            &self,
            uow: &mut Transaction,
            _name: ProjectorNameOwned,
        ) -> Result<(), ProjectionCheckpointStoreError> {
            uow.pending.checkpoint = None;
            Ok(())
        }
    }

    #[tokio::test]
    async fn catch_up_advances_past_already_processed_events() {
        tokio::spawn(async move {
            let store = Store {
                calls: AtomicUsize::new(0),
            };
            let projector = CounterProjector {
                store: &store,
                reject: false,
            };
            let first = event();
            let mut second = event();
            second.event_sequence = EventSequence::try_from(2).unwrap();
            let factory = Factory::default();
            factory.0.lock().unwrap().processed.insert((
                ProjectorNameOwned::from(ProjectorName::new("counter")),
                first.event_id,
            ));
            let mut catch_up = DefaultProjectionCatchUp::new(
                Feed(vec![first, second.clone()]),
                Checkpoints,
                ProcessedStore,
                factory.clone(),
                ProjectionCatchUpConfig {
                    batch_size: EventFeedBatchSize::new(NonZeroU32::new(10).unwrap()),
                },
            );
            catch_up.run_until_idle(&projector).await.unwrap();
            let db = factory.0.lock().unwrap();
            assert_eq!(db.checkpoint, Some(second.event_sequence));
            assert_eq!(db.processed.len(), 2);
            assert!(db.changes.is_empty());
            assert_eq!(db.writes, 1);
            assert_eq!(store.calls.load(Ordering::SeqCst), 1);
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn catch_up_failure_rolls_back_checkpoint_and_processed_marker() {
        let store = Store {
            calls: AtomicUsize::new(0),
        };
        let projector = CounterProjector {
            store: &store,
            reject: true,
        };
        let factory = Factory::default();
        let mut catch_up = DefaultProjectionCatchUp::new(
            Feed(vec![event()]),
            Checkpoints,
            ProcessedStore,
            factory.clone(),
            ProjectionCatchUpConfig {
                batch_size: EventFeedBatchSize::new(NonZeroU32::new(10).unwrap()),
            },
        );
        assert!(matches!(
            catch_up.run_until_idle(&projector).await,
            Err(ProjectionCatchUpError::Projection(_))
        ));
        let db = factory.0.lock().unwrap();
        assert_eq!(db.checkpoint, None);
        assert!(db.changes.is_empty());
        assert_eq!(db.writes, 0);
        assert!(db.processed.is_empty());
    }

    struct TestSubscriber {
        events: Vec<EventEnvelope>,
        acknowledgements: Arc<Mutex<Vec<(EventId, bool)>>>,
    }

    struct TestConsumer {
        events: std::vec::IntoIter<EventEnvelope>,
        acknowledgements: Arc<Mutex<Vec<(EventId, bool)>>>,
    }

    struct TestDelivery {
        event: EventEnvelope,
        acknowledgements: Arc<Mutex<Vec<(EventId, bool)>>>,
    }

    impl Subscriber<EventEnvelope> for TestSubscriber {
        type Consumer = TestConsumer;
        type Selector = EventSelector;

        async fn subscribe(
            &self,
            group: &ConsumerGroup,
            subscription: Subscription<'_, EventSelector>,
        ) -> Result<TestConsumer, SubscriberError> {
            assert_eq!(group.to_string(), "projector_counter");
            assert_eq!(
                subscription,
                Subscription::AnyOf(&[EventSelector::new::<Counter>(EventName::new("opened"))])
            );
            Ok(TestConsumer {
                events: self.events.clone().into_iter(),
                acknowledgements: self.acknowledgements.clone(),
            })
        }
    }

    impl Consumer<EventEnvelope> for TestConsumer {
        type Delivery = TestDelivery;

        async fn next(&mut self) -> Result<TestDelivery, ConsumerError> {
            let event = self.events.next().ok_or_else(|| {
                ConsumerError::Next(Box::new(std::io::Error::other("end of test stream")))
            })?;
            Ok(TestDelivery {
                event,
                acknowledgements: self.acknowledgements.clone(),
            })
        }
    }

    impl Delivery<EventEnvelope> for TestDelivery {
        fn message(&self) -> &EventEnvelope {
            &self.event
        }

        async fn ack(&mut self) -> Result<(), DeliveryError> {
            self.acknowledgements
                .lock()
                .unwrap()
                .push((self.event.event_id, true));
            Ok(())
        }

        async fn nack(&mut self) -> Result<(), DeliveryError> {
            self.acknowledgements
                .lock()
                .unwrap()
                .push((self.event.event_id, false));
            Ok(())
        }
    }

    #[tokio::test]
    async fn concrete_worker_can_spawn_and_subscribes_to_declared_selectors() {
        tokio::spawn(async move {
            let store = Store {
                calls: AtomicUsize::new(0),
            };
            let projector = CounterProjector {
                store: &store,
                reject: false,
            };
            let acknowledgements = Arc::new(Mutex::new(Vec::new()));
            let input = event();
            let mut unmatched = event();
            unmatched.event_name = EventNameOwned::from(EventName::new("other"));
            let mut invalid = event();
            invalid.payload =
                SerializedEventPayload::try_from(serde_json::json!({"type": "unknown"})).unwrap();
            let expected = [
                (invalid.event_id, false),
                (input.event_id, true),
                (input.event_id, true),
                (unmatched.event_id, true),
            ];
            let subscriber = TestSubscriber {
                events: vec![invalid, input.clone(), input, unmatched],
                acknowledgements: acknowledgements.clone(),
            };
            let factory = Factory::default();
            let worker = DefaultProjectorWorker::new(
                DefaultProjectorRunner::new(
                    ProcessedStore,
                    ChangeEnqueuer { reject: false },
                    factory.clone(),
                ),
                subscriber,
            );
            assert!(matches!(
                worker.run_forever(&projector).await,
                Err(ProjectorWorkerError::Consumer(_))
            ));
            assert_eq!(acknowledgements.lock().unwrap().as_slice(), expected);
            assert_eq!(store.calls.load(Ordering::SeqCst), 1);
            assert_eq!(factory.0.lock().unwrap().writes, 1);
        })
        .await
        .unwrap();
    }
}
