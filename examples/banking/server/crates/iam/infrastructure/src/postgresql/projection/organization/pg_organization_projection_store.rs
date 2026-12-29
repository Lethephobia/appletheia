use appletheia::{
    domain::{AggregateId, EventOccurredAt},
    infrastructure::postgresql::PgUnitOfWork,
};
use banking_iam_application::{OrganizationProjectionStore, OrganizationProjectionStoreError};
use banking_iam_domain::{
    OrganizationDescription, OrganizationDisplayName, OrganizationHandle, OrganizationId,
    OrganizationOwner, OrganizationPictureRef, OrganizationStatus, OrganizationWebsiteUrl,
};
use jiff_sqlx::ToSqlx;

pub struct PgOrganizationProjectionStore;

impl PgOrganizationProjectionStore {
    fn status_value(status: OrganizationStatus) -> &'static str {
        match status {
            OrganizationStatus::Active => "active",
            OrganizationStatus::Deleted => "deleted",
        }
    }
}

impl OrganizationProjectionStore for PgOrganizationProjectionStore {
    type Uow = PgUnitOfWork;

    async fn insert_organization(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        created_at: EventOccurredAt,
        owner: OrganizationOwner,
        handle: &OrganizationHandle,
        display_name: &OrganizationDisplayName,
    ) -> Result<(), OrganizationProjectionStoreError> {
        let OrganizationOwner::User(owner_user_id) = owner;
        sqlx::query(
            "INSERT INTO organizations (id, status, created_at, owner_user_id, handle, display_name)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(organization_id.value())
        .bind(Self::status_value(OrganizationStatus::Active))
        .bind(created_at.value().to_sqlx())
        .bind(owner_user_id.value())
        .bind(handle.value())
        .bind(display_name.value())
        .execute(&mut **uow.transaction_mut())
        .await
        .map_err(|source| OrganizationProjectionStoreError::Persistence(Box::new(source)))?;
        Ok(())
    }

    async fn set_owner(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        owner: OrganizationOwner,
    ) -> Result<(), OrganizationProjectionStoreError> {
        let OrganizationOwner::User(owner_user_id) = owner;
        let result = sqlx::query("UPDATE organizations SET owner_user_id = $2 WHERE id = $1")
            .bind(organization_id.value())
            .bind(owner_user_id.value())
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| OrganizationProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(OrganizationProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_handle(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        handle: &OrganizationHandle,
    ) -> Result<(), OrganizationProjectionStoreError> {
        let result = sqlx::query("UPDATE organizations SET handle = $2 WHERE id = $1")
            .bind(organization_id.value())
            .bind(handle.value())
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| OrganizationProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(OrganizationProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_display_name(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        display_name: &OrganizationDisplayName,
    ) -> Result<(), OrganizationProjectionStoreError> {
        let result = sqlx::query("UPDATE organizations SET display_name = $2 WHERE id = $1")
            .bind(organization_id.value())
            .bind(display_name.value())
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| OrganizationProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(OrganizationProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_description(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        description: &Option<OrganizationDescription>,
    ) -> Result<(), OrganizationProjectionStoreError> {
        let result = sqlx::query("UPDATE organizations SET description = $2 WHERE id = $1")
            .bind(organization_id.value())
            .bind(description.as_ref().map(OrganizationDescription::value))
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| OrganizationProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(OrganizationProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_website_url(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        website_url: &Option<OrganizationWebsiteUrl>,
    ) -> Result<(), OrganizationProjectionStoreError> {
        let result = sqlx::query("UPDATE organizations SET website_url = $2 WHERE id = $1")
            .bind(organization_id.value())
            .bind(website_url.as_ref().map(|url| url.value().as_str()))
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| OrganizationProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(OrganizationProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_picture(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        picture: &Option<OrganizationPictureRef>,
    ) -> Result<(), OrganizationProjectionStoreError> {
        let result = sqlx::query("UPDATE organizations SET picture = $2 WHERE id = $1")
            .bind(organization_id.value())
            .bind(picture.as_ref().map(sqlx::types::Json))
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| OrganizationProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(OrganizationProjectionStoreError::NotFound);
        }
        Ok(())
    }

    async fn set_status(
        &self,
        uow: &mut Self::Uow,
        organization_id: OrganizationId,
        status: OrganizationStatus,
    ) -> Result<(), OrganizationProjectionStoreError> {
        let result = sqlx::query("UPDATE organizations SET status = $2 WHERE id = $1")
            .bind(organization_id.value())
            .bind(Self::status_value(status))
            .execute(&mut **uow.transaction_mut())
            .await
            .map_err(|source| OrganizationProjectionStoreError::Persistence(Box::new(source)))?;
        if result.rows_affected() == 0 {
            return Err(OrganizationProjectionStoreError::NotFound);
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
        OrganizationProjector, OrganizationProjectorError, OrganizationReadModel,
    };
    use banking_iam_domain::{
        Organization, OrganizationEventPayload, OrganizationPictureObjectName, UserId,
    };
    use jiff::Timestamp;
    use sqlx::{PgPool, Row};
    use uuid::Uuid;

    fn envelope(
        id: OrganizationId,
        version: i64,
        payload: OrganizationEventPayload,
    ) -> EventEnvelope {
        let message_id = MessageId::new();
        let correlation_id = CorrelationId::from(message_id.value());
        EventEnvelope {
            event_sequence: version.try_into().unwrap(),
            event_id: EventId::new(),
            aggregate_type: Organization::TYPE.into(),
            aggregate_id: id.value().into(),
            aggregate_version: version.try_into().unwrap(),
            event_name: payload.name().into(),
            payload: payload.try_into_json_value().unwrap().try_into().unwrap(),
            occurred_at: Timestamp::new(version, 0).unwrap().into(),
            correlation_id,
            causation_id: CausationId::from(message_id),
            context: RequestContext::new(correlation_id, message_id, Principal::System).unwrap(),
        }
    }

    async fn project(
        uow: &mut PgUnitOfWork,
        id: OrganizationId,
        version: i64,
        payload: OrganizationEventPayload,
    ) {
        let projector = OrganizationProjector::new(PgOrganizationProjectionStore);
        let selector = EventSelector::new::<Organization>(payload.name());
        assert!(
            OrganizationProjector::<PgOrganizationProjectionStore>::EVENT_SELECTORS
                .contains(&selector)
        );
        let input = envelope(id, version, payload);
        let changes = projector.project(uow, &input).await.unwrap();
        let organization = ReadModelRef::new::<OrganizationReadModel>(id);
        assert_eq!(changes, [ReadModelChange::from(organization)]);
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn organization_events_update_the_projection_and_notify_only_the_organization(
        pool: PgPool,
    ) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let id = OrganizationId::new();
        let owner_id = UserId::new();
        let new_owner_id = UserId::new();
        let created = OrganizationEventPayload::Created {
            owner: OrganizationOwner::User(owner_id),
            handle: OrganizationHandle::try_from("acme").unwrap(),
            display_name: OrganizationDisplayName::try_from("Acme").unwrap(),
        };
        project(&mut uow, id, 1, created).await;

        let initial = sqlx::query(
            "SELECT status, owner_user_id, handle, display_name FROM organizations WHERE id = $1",
        )
        .bind(id.value())
        .fetch_one(&mut **uow.transaction_mut())
        .await
        .unwrap();
        assert_eq!(initial.get::<String, _>("status"), "active");
        assert_eq!(initial.get::<Uuid, _>("owner_user_id"), owner_id.value());
        assert_eq!(initial.get::<String, _>("handle"), "acme");
        assert_eq!(initial.get::<String, _>("display_name"), "Acme");

        let picture = OrganizationPictureRef::object_name(
            OrganizationPictureObjectName::try_from(
                "organizations/00000000-0000-0000-0000-000000000001/pictures/00000000-0000-0000-0000-000000000002",
            ).unwrap(),
        );
        let events = [
            OrganizationEventPayload::OwnershipTransferred {
                owner: OrganizationOwner::User(new_owner_id),
                old_owner: OrganizationOwner::User(owner_id),
            },
            OrganizationEventPayload::HandleChanged {
                handle: OrganizationHandle::try_from("acme-labs").unwrap(),
            },
            OrganizationEventPayload::DisplayNameChanged {
                display_name: OrganizationDisplayName::try_from("Acme Labs").unwrap(),
            },
            OrganizationEventPayload::DescriptionSet {
                description: Some(OrganizationDescription::try_from("Research lab").unwrap()),
            },
            OrganizationEventPayload::WebsiteUrlSet {
                website_url: Some(
                    OrganizationWebsiteUrl::try_from("https://acme.example.com/").unwrap(),
                ),
            },
            OrganizationEventPayload::PictureSet {
                picture: Some(picture.clone()),
                old_picture: None,
            },
        ];
        let mut versions = 2..;
        for (payload, version) in events.into_iter().zip(&mut versions) {
            project(&mut uow, id, version, payload).await;
        }

        let updated = sqlx::query(
            "SELECT description, website_url, picture FROM organizations WHERE id = $1",
        )
        .bind(id.value())
        .fetch_one(&mut **uow.transaction_mut())
        .await
        .unwrap();
        assert_eq!(updated.get::<String, _>("description"), "Research lab");
        assert_eq!(
            updated.get::<String, _>("website_url"),
            "https://acme.example.com/"
        );
        assert_eq!(
            updated.get::<serde_json::Value, _>("picture"),
            serde_json::to_value(&picture).unwrap()
        );

        let final_events = [
            OrganizationEventPayload::DescriptionSet { description: None },
            OrganizationEventPayload::WebsiteUrlSet { website_url: None },
            OrganizationEventPayload::PictureSet {
                picture: None,
                old_picture: Some(picture),
            },
            OrganizationEventPayload::Deleted,
        ];
        for (payload, version) in final_events.into_iter().zip(versions) {
            project(&mut uow, id, version, payload).await;
        }

        let row = sqlx::query(
            "SELECT status, created_at, owner_user_id, handle, display_name,
                    description IS NULL AND website_url IS NULL AND picture IS NULL AS cleared
             FROM organizations WHERE id = $1",
        )
        .bind(id.value())
        .fetch_one(&mut **uow.transaction_mut())
        .await
        .unwrap();
        assert_eq!(row.get::<String, _>("status"), "deleted");
        assert_eq!(
            row.get::<jiff_sqlx::Timestamp, _>("created_at").to_jiff(),
            Timestamp::new(1, 0).unwrap()
        );
        assert_eq!(row.get::<Uuid, _>("owner_user_id"), new_owner_id.value());
        assert_eq!(row.get::<String, _>("handle"), "acme-labs");
        assert_eq!(row.get::<String, _>("display_name"), "Acme Labs");
        assert!(row.get::<bool, _>("cleared"));
    }

    #[sqlx::test(migrations = "../../../migrations/postgresql")]
    #[ignore = "requires Banking PostgreSQL with pg_bigm"]
    async fn missing_organization_returns_a_store_error_instead_of_a_change(pool: PgPool) {
        let mut uow = PgUnitOfWorkFactory::new(pool).begin().await.unwrap();
        let projector = OrganizationProjector::new(PgOrganizationProjectionStore);
        let input = envelope(OrganizationId::new(), 2, OrganizationEventPayload::Deleted);
        assert!(matches!(
            projector.project(&mut uow, &input).await,
            Err(OrganizationProjectorError::OrganizationProjectionStore(
                OrganizationProjectionStoreError::NotFound
            ))
        ));
    }
}
