use appletheia::{
    domain::{AggregateId, EventOccurredAt},
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    OrganizationJoinRequestInsertion, OrganizationJoinRequestProjectionStore,
    OrganizationJoinRequestProjectionStoreError,
};
use banking_iam_domain::{OrganizationJoinRequestId, OrganizationJoinRequestStatus};
use jiff_sqlx::ToSqlx;

pub struct PgOrganizationJoinRequestProjectionStore;

impl PgOrganizationJoinRequestProjectionStore {
    fn status_value(status: OrganizationJoinRequestStatus) -> &'static str {
        match status {
            OrganizationJoinRequestStatus::Pending => "pending",
            OrganizationJoinRequestStatus::Approved => "approved",
            OrganizationJoinRequestStatus::Rejected => "rejected",
            OrganizationJoinRequestStatus::Canceled => "canceled",
        }
    }
}

impl OrganizationJoinRequestProjectionStore for PgOrganizationJoinRequestProjectionStore {
    type Uow = PgUnitOfWork;

    async fn insert_organization_join_request(
        &self,
        uow: &mut Self::Uow,
        insertion: OrganizationJoinRequestInsertion,
    ) -> Result<(), OrganizationJoinRequestProjectionStoreError> {
        sqlx::query(
            "INSERT INTO organization_join_requests (
                id, status, created_at, organization_id, requester_id
             ) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(insertion.id.value())
        .bind(Self::status_value(insertion.status))
        .bind(insertion.created_at.value().to_sqlx())
        .bind(insertion.organization_id.value())
        .bind(insertion.requester_id.value())
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| {
            OrganizationJoinRequestProjectionStoreError::Persistence(Box::new(source))
        })?;
        Ok(())
    }

    async fn update_status_and_resolved_at(
        &self,
        uow: &mut Self::Uow,
        organization_join_request_id: OrganizationJoinRequestId,
        status: OrganizationJoinRequestStatus,
        resolved_at: EventOccurredAt,
    ) -> Result<(), OrganizationJoinRequestProjectionStoreError> {
        let result = sqlx::query(
            "UPDATE organization_join_requests
             SET status = $2, resolved_at = $3
             WHERE id = $1",
        )
        .bind(organization_join_request_id.value())
        .bind(Self::status_value(status))
        .bind(resolved_at.value().to_sqlx())
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| {
            OrganizationJoinRequestProjectionStoreError::Persistence(Box::new(source))
        })?;
        if result.rows_affected() == 0 {
            return Err(OrganizationJoinRequestProjectionStoreError::NotFound);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use appletheia::{
        application::{
            event::{EventEnvelope, EventSelector},
            projection::Projector,
            read_model::{ReadModelChange, ReadModelRef},
            request_context::{CausationId, CorrelationId, MessageId, Principal, RequestContext},
            unit_of_work::UnitOfWorkFactory,
        },
        domain::{Aggregate, EventId, EventPayload},
        infrastructure::postgresql::PgUnitOfWorkFactory,
    };
    use banking_iam_application::{
        OrganizationJoinRequestProjector, OrganizationJoinRequestProjectorError,
        OrganizationJoinRequestReadModel,
    };
    use banking_iam_domain::{
        OrganizationId, OrganizationJoinRequest, OrganizationJoinRequestEventPayload, UserId,
    };
    use jiff::Timestamp;
    use sqlx::{PgPool, Row};
    use uuid::Uuid;

    #[test]
    fn selects_all_join_request_events() {
        let selectors = OrganizationJoinRequestProjector::<PgOrganizationJoinRequestProjectionStore>::EVENT_SELECTORS;
        for name in [
            OrganizationJoinRequestEventPayload::SUBMITTED,
            OrganizationJoinRequestEventPayload::APPROVED,
            OrganizationJoinRequestEventPayload::REJECTED,
            OrganizationJoinRequestEventPayload::CANCELED,
        ] {
            assert!(selectors.contains(&EventSelector::new::<OrganizationJoinRequest>(name)));
        }
    }

    fn envelope(
        id: OrganizationJoinRequestId,
        sequence: i64,
        version: i64,
        payload: OrganizationJoinRequestEventPayload,
    ) -> EventEnvelope {
        let message_id = MessageId::new();
        let correlation_id = CorrelationId::from(message_id.value());
        EventEnvelope {
            event_sequence: sequence.try_into().unwrap(),
            event_id: EventId::new(),
            aggregate_type: OrganizationJoinRequest::TYPE.into(),
            aggregate_id: id.value().into(),
            aggregate_version: version.try_into().unwrap(),
            event_name: payload.name().into(),
            payload: payload.try_into_json_value().unwrap().try_into().unwrap(),
            occurred_at: Timestamp::new(sequence, 123_456_000).unwrap().into(),
            correlation_id,
            causation_id: CausationId::from(message_id),
            context: RequestContext::new(correlation_id, message_id, Principal::System).unwrap(),
        }
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn submission_and_resolution_preserve_request_details_and_notify_watchers(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let projector =
            OrganizationJoinRequestProjector::new(PgOrganizationJoinRequestProjectionStore);
        let organization_id = OrganizationId::new();
        let requester_id = UserId::new();

        for (sequence, payload, status) in [
            (
                2,
                OrganizationJoinRequestEventPayload::Approved {
                    organization_id,
                    requester_id,
                },
                "approved",
            ),
            (
                4,
                OrganizationJoinRequestEventPayload::Rejected {
                    organization_id,
                    requester_id,
                },
                "rejected",
            ),
            (
                6,
                OrganizationJoinRequestEventPayload::Canceled {
                    organization_id,
                    requester_id,
                },
                "canceled",
            ),
        ] {
            let id = OrganizationJoinRequestId::new();
            let submitted = envelope(
                id,
                sequence - 1,
                1,
                OrganizationJoinRequestEventPayload::Submitted {
                    organization_id,
                    requester_id,
                },
            );
            let resolved = envelope(id, sequence, 2, payload);
            for (input, expected_status, expected_resolved_at) in [
                (&submitted, "pending", None),
                (&resolved, status, Some(resolved.occurred_at.value())),
            ] {
                let changes = projector.project(&mut uow, input).await.unwrap();
                let join_request = ReadModelRef::new::<OrganizationJoinRequestReadModel>(id);
                assert_eq!(changes, [ReadModelChange::from(join_request)]);
                let row = sqlx::query(
                    "SELECT status, created_at, resolved_at, organization_id, requester_id
                     FROM organization_join_requests WHERE id = $1",
                )
                .bind(id.value())
                .fetch_one(&mut **uow.transaction_mut())
                .await
                .unwrap();
                assert_eq!(row.get::<String, _>("status"), expected_status);
                assert_eq!(
                    row.get::<jiff_sqlx::Timestamp, _>("created_at").to_jiff(),
                    submitted.occurred_at.value()
                );
                assert_eq!(
                    row.get::<Option<jiff_sqlx::Timestamp>, _>("resolved_at")
                        .map(|timestamp| timestamp.to_jiff()),
                    expected_resolved_at
                );
                assert_eq!(
                    row.get::<Uuid, _>("organization_id"),
                    organization_id.value()
                );
                assert_eq!(row.get::<Uuid, _>("requester_id"), requester_id.value());
            }
        }
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn resolving_a_missing_join_request_returns_not_found_instead_of_a_change(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let projector =
            OrganizationJoinRequestProjector::new(PgOrganizationJoinRequestProjectionStore);
        let input = envelope(
            OrganizationJoinRequestId::new(),
            2,
            2,
            OrganizationJoinRequestEventPayload::Canceled {
                organization_id: OrganizationId::new(),
                requester_id: UserId::new(),
            },
        );
        assert!(matches!(
            projector.project(&mut uow, &input).await,
            Err(
                OrganizationJoinRequestProjectorError::OrganizationJoinRequestProjectionStore(
                    OrganizationJoinRequestProjectionStoreError::NotFound
                )
            )
        ));
    }
}
