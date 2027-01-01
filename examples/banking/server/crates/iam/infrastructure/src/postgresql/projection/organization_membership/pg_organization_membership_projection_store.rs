use appletheia::{
    domain::{AggregateId, EventOccurredAt},
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    OrganizationMembershipProjectionStore, OrganizationMembershipProjectionStoreError,
};
use banking_iam_domain::{
    OrganizationId, OrganizationMembershipId, OrganizationMembershipStatus, UserId,
};
use jiff_sqlx::ToSqlx;

pub struct PgOrganizationMembershipProjectionStore;

impl PgOrganizationMembershipProjectionStore {
    fn status_value(status: OrganizationMembershipStatus) -> &'static str {
        match status {
            OrganizationMembershipStatus::Active => "active",
            OrganizationMembershipStatus::Deleted => "deleted",
        }
    }
}

impl OrganizationMembershipProjectionStore for PgOrganizationMembershipProjectionStore {
    type Uow = PgUnitOfWork;

    async fn insert_organization_membership(
        &self,
        uow: &mut Self::Uow,
        organization_membership_id: OrganizationMembershipId,
        created_at: EventOccurredAt,
        organization_id: OrganizationId,
        user_id: UserId,
    ) -> Result<(), OrganizationMembershipProjectionStoreError> {
        sqlx::query(
            "INSERT INTO organization_memberships (id, status, created_at, organization_id, user_id)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(organization_membership_id.value())
        .bind(Self::status_value(OrganizationMembershipStatus::Active))
        .bind(created_at.value().to_sqlx())
        .bind(organization_id.value())
        .bind(user_id.value())
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| OrganizationMembershipProjectionStoreError::Persistence(Box::new(source)))?;
        Ok(())
    }

    async fn set_status(
        &self,
        uow: &mut Self::Uow,
        organization_membership_id: OrganizationMembershipId,
        status: OrganizationMembershipStatus,
    ) -> Result<(), OrganizationMembershipProjectionStoreError> {
        let result = sqlx::query("UPDATE organization_memberships SET status = $2 WHERE id = $1")
            .bind(organization_membership_id.value())
            .bind(Self::status_value(status))
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| {
                OrganizationMembershipProjectionStoreError::Persistence(Box::new(source))
            })?;
        if result.rows_affected() == 0 {
            return Err(OrganizationMembershipProjectionStoreError::NotFound);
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
        OrganizationMembershipProjector, OrganizationMembershipProjectorError,
        OrganizationMembershipReadModel,
    };
    use banking_iam_domain::{OrganizationMembership, OrganizationMembershipEventPayload};
    use jiff::Timestamp;
    use sqlx::{PgPool, Row};
    use uuid::Uuid;

    fn envelope(
        id: OrganizationMembershipId,
        sequence: i64,
        version: i64,
        payload: OrganizationMembershipEventPayload,
    ) -> EventEnvelope {
        let message_id = MessageId::new();
        let correlation_id = CorrelationId::from(message_id.value());
        EventEnvelope {
            event_sequence: sequence.try_into().unwrap(),
            event_id: EventId::new(),
            aggregate_type: OrganizationMembership::TYPE.into(),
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
    async fn late_deletion_only_changes_the_original_membership(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let projector =
            OrganizationMembershipProjector::new(PgOrganizationMembershipProjectionStore);
        let organization_id = OrganizationId::new();
        let user_id = UserId::new();
        let original_id = OrganizationMembershipId::new();
        let rejoined_id = OrganizationMembershipId::new();
        let created = OrganizationMembershipEventPayload::Created {
            organization_id,
            user_id,
        };
        let deleted = OrganizationMembershipEventPayload::Deleted {
            organization_id,
            user_id,
        };

        for (id, sequence, version, payload) in [
            (original_id, 1, 1, created.clone()),
            (rejoined_id, 3, 1, created),
            (original_id, 2, 2, deleted),
        ] {
            let selector = EventSelector::new::<OrganizationMembership>(payload.name());
            assert!(
                OrganizationMembershipProjector::<PgOrganizationMembershipProjectionStore>::EVENT_SELECTORS
                    .contains(&selector)
            );
            let input = envelope(id, sequence, version, payload);
            let changes = projector.project(&mut uow, &input).await.unwrap();
            let membership = ReadModelRef::new::<OrganizationMembershipReadModel>(id);
            assert_eq!(changes, [ReadModelChange::from(membership)]);
        }

        for (id, status, sequence) in [(original_id, "deleted", 1), (rejoined_id, "active", 3)] {
            let row = sqlx::query(
                "SELECT status, created_at, organization_id, user_id
                 FROM organization_memberships WHERE id = $1",
            )
            .bind(id.value())
            .fetch_one(&mut **uow.transaction_mut())
            .await
            .unwrap();
            assert_eq!(row.get::<String, _>("status"), status);
            assert_eq!(
                row.get::<jiff_sqlx::Timestamp, _>("created_at").to_jiff(),
                Timestamp::new(sequence, 123_456_000).unwrap()
            );
            assert_eq!(
                row.get::<Uuid, _>("organization_id"),
                organization_id.value()
            );
            assert_eq!(row.get::<Uuid, _>("user_id"), user_id.value());
        }
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn missing_membership_returns_a_store_error_instead_of_a_change(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let projector =
            OrganizationMembershipProjector::new(PgOrganizationMembershipProjectionStore);
        let input = envelope(
            OrganizationMembershipId::new(),
            2,
            2,
            OrganizationMembershipEventPayload::Deleted {
                organization_id: OrganizationId::new(),
                user_id: UserId::new(),
            },
        );
        assert!(matches!(
            projector.project(&mut uow, &input).await,
            Err(
                OrganizationMembershipProjectorError::OrganizationMembershipProjectionStore(
                    OrganizationMembershipProjectionStoreError::NotFound
                )
            )
        ));
    }
}
