use appletheia::{
    domain::{AggregateId, EventOccurredAt},
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{
    OrganizationInvitationInsertion, OrganizationInvitationProjectionStore,
    OrganizationInvitationProjectionStoreError,
};
use banking_iam_domain::{
    OrganizationInvitationExpiresAt, OrganizationInvitationId, OrganizationInvitationIssuer,
    OrganizationInvitationStatus,
};
use jiff_sqlx::ToSqlx;
use uuid::Uuid;

pub struct PgOrganizationInvitationProjectionStore;

impl PgOrganizationInvitationProjectionStore {
    fn status_value(status: OrganizationInvitationStatus) -> &'static str {
        match status {
            OrganizationInvitationStatus::Pending => "pending",
            OrganizationInvitationStatus::Accepted => "accepted",
            OrganizationInvitationStatus::Declined => "declined",
            OrganizationInvitationStatus::Canceled => "canceled",
        }
    }

    fn issuer_user_id(issuer: OrganizationInvitationIssuer) -> Option<Uuid> {
        match issuer {
            OrganizationInvitationIssuer::User(id) => Some(id.value()),
            OrganizationInvitationIssuer::System => None,
        }
    }
}

impl OrganizationInvitationProjectionStore for PgOrganizationInvitationProjectionStore {
    type Uow = PgUnitOfWork;

    async fn insert_organization_invitation(
        &self,
        uow: &mut Self::Uow,
        insertion: OrganizationInvitationInsertion,
    ) -> Result<(), OrganizationInvitationProjectionStoreError> {
        sqlx::query(
            "INSERT INTO organization_invitations (
                id, status, created_at, issued_at, expires_at,
                organization_id, invitee_id, issuer_user_id
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(insertion.id.value())
        .bind(Self::status_value(insertion.status))
        .bind(insertion.created_at.value().to_sqlx())
        .bind(insertion.issued_at.value().to_sqlx())
        .bind(insertion.expires_at.value().to_sqlx())
        .bind(insertion.organization_id.value())
        .bind(insertion.invitee_id.value())
        .bind(Self::issuer_user_id(insertion.issuer))
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| {
            OrganizationInvitationProjectionStoreError::Persistence(Box::new(source))
        })?;
        Ok(())
    }

    async fn update_issuer_and_issued_at_and_expires_at(
        &self,
        uow: &mut Self::Uow,
        organization_invitation_id: OrganizationInvitationId,
        issuer: OrganizationInvitationIssuer,
        issued_at: EventOccurredAt,
        expires_at: OrganizationInvitationExpiresAt,
    ) -> Result<(), OrganizationInvitationProjectionStoreError> {
        let result = sqlx::query(
            "UPDATE organization_invitations
             SET issuer_user_id = $2, issued_at = $3, expires_at = $4
             WHERE id = $1",
        )
        .bind(organization_invitation_id.value())
        .bind(Self::issuer_user_id(issuer))
        .bind(issued_at.value().to_sqlx())
        .bind(expires_at.value().to_sqlx())
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| {
            OrganizationInvitationProjectionStoreError::Persistence(Box::new(source))
        })?;
        if result.rows_affected() == 0 {
            return Err(OrganizationInvitationProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn update_status_and_resolved_at(
        &self,
        uow: &mut Self::Uow,
        organization_invitation_id: OrganizationInvitationId,
        status: OrganizationInvitationStatus,
        resolved_at: EventOccurredAt,
    ) -> Result<(), OrganizationInvitationProjectionStoreError> {
        let result = sqlx::query(
            "UPDATE organization_invitations
             SET status = $2, resolved_at = $3
             WHERE id = $1",
        )
        .bind(organization_invitation_id.value())
        .bind(Self::status_value(status))
        .bind(resolved_at.value().to_sqlx())
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| {
            OrganizationInvitationProjectionStoreError::Persistence(Box::new(source))
        })?;
        if result.rows_affected() == 0 {
            return Err(OrganizationInvitationProjectionStoreError::NotFound);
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
        OrganizationInvitationProjector, OrganizationInvitationProjectorError,
        OrganizationInvitationReadModel,
    };
    use banking_iam_domain::{
        OrganizationId, OrganizationInvitation, OrganizationInvitationEventPayload, UserId,
    };
    use jiff::Timestamp;
    use sqlx::{PgPool, Row};

    #[test]
    fn selects_all_invitation_events() {
        let selectors = OrganizationInvitationProjector::<PgOrganizationInvitationProjectionStore>::EVENT_SELECTORS;
        for name in [
            OrganizationInvitationEventPayload::ISSUED,
            OrganizationInvitationEventPayload::REISSUED,
            OrganizationInvitationEventPayload::ACCEPTED,
            OrganizationInvitationEventPayload::DECLINED,
            OrganizationInvitationEventPayload::CANCELED,
        ] {
            assert!(selectors.contains(&EventSelector::new::<OrganizationInvitation>(name)));
        }
    }

    fn envelope(
        id: OrganizationInvitationId,
        sequence: i64,
        version: i64,
        payload: OrganizationInvitationEventPayload,
    ) -> EventEnvelope {
        let message_id = MessageId::new();
        let correlation_id = CorrelationId::from(message_id.value());
        EventEnvelope {
            event_sequence: sequence.try_into().unwrap(),
            event_id: EventId::new(),
            aggregate_type: OrganizationInvitation::TYPE.into(),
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
    async fn reissue_updates_the_issuer_and_deadline_without_changing_the_original_invitation(
        pool: PgPool,
    ) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let projector =
            OrganizationInvitationProjector::new(PgOrganizationInvitationProjectionStore);
        let id = OrganizationInvitationId::new();
        let organization_id = OrganizationId::new();
        let invitee_id = UserId::new();
        let issuer_id = UserId::new();
        let issuer = OrganizationInvitationIssuer::User(issuer_id);
        let expires_at = OrganizationInvitationExpiresAt::from(Timestamp::from_second(2).unwrap());
        let next_expires_at =
            OrganizationInvitationExpiresAt::from(Timestamp::from_second(10).unwrap());
        let issued = envelope(
            id,
            1,
            1,
            OrganizationInvitationEventPayload::Issued {
                organization_id,
                invitee_id,
                issuer,
                expires_at,
            },
        );
        let reissued = envelope(
            id,
            2,
            2,
            OrganizationInvitationEventPayload::Reissued {
                previous_issuer: issuer,
                issuer: OrganizationInvitationIssuer::System,
                expires_at: next_expires_at,
            },
        );

        for (input, expected_issuer, expected_expiration) in [
            (&issued, Some(issuer_id.value()), expires_at),
            (&reissued, None, next_expires_at),
        ] {
            let changes = projector.project(&mut uow, input).await.unwrap();
            let invitation = ReadModelRef::new::<OrganizationInvitationReadModel>(id);
            assert_eq!(changes, [ReadModelChange::from(invitation)]);
            let row = sqlx::query(
                "SELECT status, created_at, issued_at, expires_at, resolved_at,
                        organization_id, invitee_id, issuer_user_id
                 FROM organization_invitations WHERE id = $1",
            )
            .bind(id.value())
            .fetch_one(&mut **uow.transaction_mut())
            .await
            .unwrap();
            assert_eq!(row.get::<String, _>("status"), "pending");
            assert!(
                row.get::<Option<jiff_sqlx::Timestamp>, _>("resolved_at")
                    .is_none()
            );
            assert_eq!(
                row.get::<Uuid, _>("organization_id"),
                organization_id.value()
            );
            assert_eq!(row.get::<Uuid, _>("invitee_id"), invitee_id.value());
            assert_eq!(
                row.get::<Option<Uuid>, _>("issuer_user_id"),
                expected_issuer
            );
            assert_eq!(
                row.get::<jiff_sqlx::Timestamp, _>("created_at").to_jiff(),
                issued.occurred_at.value()
            );
            assert_eq!(
                row.get::<jiff_sqlx::Timestamp, _>("issued_at").to_jiff(),
                input.occurred_at.value()
            );
            assert_eq!(
                row.get::<jiff_sqlx::Timestamp, _>("expires_at").to_jiff(),
                expected_expiration.value()
            );
        }
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn terminal_events_preserve_the_invitation_and_notify_its_watchers(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let projector =
            OrganizationInvitationProjector::new(PgOrganizationInvitationProjectionStore);
        let organization_id = OrganizationId::new();
        let invitee_id = UserId::new();
        for (sequence, payload, status) in [
            (
                2,
                OrganizationInvitationEventPayload::Accepted {
                    organization_id,
                    invitee_id,
                },
                "accepted",
            ),
            (
                4,
                OrganizationInvitationEventPayload::Declined {
                    organization_id,
                    invitee_id,
                },
                "declined",
            ),
            (
                6,
                OrganizationInvitationEventPayload::Canceled {
                    organization_id,
                    invitee_id,
                },
                "canceled",
            ),
        ] {
            let id = OrganizationInvitationId::new();
            let issued = envelope(
                id,
                sequence - 1,
                1,
                OrganizationInvitationEventPayload::Issued {
                    organization_id,
                    invitee_id,
                    issuer: OrganizationInvitationIssuer::System,
                    expires_at: Timestamp::from_second(10).unwrap().into(),
                },
            );
            projector.project(&mut uow, &issued).await.unwrap();
            let input = envelope(id, sequence, 2, payload);
            let changes = projector.project(&mut uow, &input).await.unwrap();
            let invitation = ReadModelRef::new::<OrganizationInvitationReadModel>(id);
            assert_eq!(changes, [ReadModelChange::from(invitation)]);
            let row = sqlx::query(
                "SELECT status, resolved_at FROM organization_invitations WHERE id = $1",
            )
            .bind(id.value())
            .fetch_one(&mut **uow.transaction_mut())
            .await
            .unwrap();
            assert_eq!(row.get::<String, _>("status"), status);
            assert_eq!(
                row.get::<jiff_sqlx::Timestamp, _>("resolved_at").to_jiff(),
                input.occurred_at.value()
            );
        }
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn updates_to_missing_invitations_return_not_found_instead_of_a_change(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let projector =
            OrganizationInvitationProjector::new(PgOrganizationInvitationProjectionStore);
        for payload in [
            OrganizationInvitationEventPayload::Reissued {
                previous_issuer: OrganizationInvitationIssuer::System,
                issuer: OrganizationInvitationIssuer::User(UserId::new()),
                expires_at: Timestamp::from_second(10).unwrap().into(),
            },
            OrganizationInvitationEventPayload::Canceled {
                organization_id: OrganizationId::new(),
                invitee_id: UserId::new(),
            },
        ] {
            let input = envelope(OrganizationInvitationId::new(), 2, 2, payload);
            assert!(matches!(
                projector.project(&mut uow, &input).await,
                Err(
                    OrganizationInvitationProjectorError::OrganizationInvitationProjectionStore(
                        OrganizationInvitationProjectionStoreError::NotFound
                    )
                )
            ));
        }
    }
}
