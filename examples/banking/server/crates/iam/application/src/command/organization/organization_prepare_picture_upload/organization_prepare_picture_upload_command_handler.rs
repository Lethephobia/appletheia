use appletheia::application::authorization::{
    AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement,
};
use appletheia::application::command::CommandHandler;
use appletheia::application::object_storage::{
    ObjectName, ObjectUploadSigner, ObjectUploadSigningRequest,
};
use appletheia::application::repository::Repository;
use appletheia::application::request_context::RequestContext;
use banking_iam_domain::OrganizationError;
use banking_iam_domain::{Organization, OrganizationPictureObjectName, OrganizationPictureRef};

use super::{
    OrganizationPreparePictureUploadCommand, OrganizationPreparePictureUploadCommandHandlerConfig,
    OrganizationPreparePictureUploadCommandHandlerError, OrganizationPreparePictureUploadOutput,
};
use crate::authorization::OrganizationAdminRelation;

pub struct OrganizationPreparePictureUploadCommandHandler<R, OUS>
where
    R: Repository,
    OUS: ObjectUploadSigner,
{
    repository: R,
    object_upload_signer: OUS,
    config: OrganizationPreparePictureUploadCommandHandlerConfig,
}

impl<R, OUS> OrganizationPreparePictureUploadCommandHandler<R, OUS>
where
    R: Repository,
    OUS: ObjectUploadSigner,
{
    pub fn new(
        repository: R,
        object_upload_signer: OUS,
        config: OrganizationPreparePictureUploadCommandHandlerConfig,
    ) -> Self {
        Self {
            repository,
            object_upload_signer,
            config,
        }
    }
}

impl<R, OUS> CommandHandler for OrganizationPreparePictureUploadCommandHandler<R, OUS>
where
    R: Repository,
    OUS: ObjectUploadSigner,
{
    type Command = OrganizationPreparePictureUploadCommand;
    type Output = OrganizationPreparePictureUploadOutput;
    type Error = OrganizationPreparePictureUploadCommandHandlerError;
    type Uow = R::Uow;

    fn authorization_plan(
        &self,
        command: &Self::Command,
    ) -> Result<AuthorizationPlan, Self::Error> {
        Ok(AuthorizationPlan::OnlyPrincipals(vec![
            PrincipalRequirement::AuthenticatedWithRelationship(RelationshipRequirement::check::<
                Organization,
            >(
                command.organization_id,
                OrganizationAdminRelation::REF,
            )),
        ]))
    }

    async fn handle(
        &self,
        uow: &mut Self::Uow,
        _request_context: &RequestContext,
        command: &Self::Command,
    ) -> Result<Self::Output, Self::Error> {
        let organization = self
            .repository
            .read_shared::<Organization>(uow, command.organization_id)
            .await?;

        if organization.is_deleted()? {
            return Err(
                OrganizationPreparePictureUploadCommandHandlerError::Organization(
                    OrganizationError::Deleted,
                ),
            );
        }

        if command.content_length.value() > self.config.max_content_length().value() {
            return Err(OrganizationPreparePictureUploadCommandHandlerError::ContentLengthTooLarge);
        }

        if !self
            .config
            .allowed_content_types()
            .contains(&command.content_type)
        {
            return Err(OrganizationPreparePictureUploadCommandHandlerError::ContentTypeNotAllowed);
        }

        let picture_object_name = OrganizationPictureObjectName::new(command.organization_id);
        let picture = OrganizationPictureRef::object_name(picture_object_name.clone());
        let object_name = ObjectName::new(picture_object_name.value().to_owned())?;
        let request = ObjectUploadSigningRequest::new(
            self.config.bucket_name().clone(),
            object_name,
            command.content_type.clone(),
            self.config.expires_in(),
        )
        .with_content_length(command.content_length)
        .with_checksum(command.checksum.clone());
        let signed_upload = self.object_upload_signer.sign(request).await?;
        Ok(OrganizationPreparePictureUploadOutput {
            picture,
            signed_upload: Box::new(signed_upload),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::authorization::OrganizationAdminRelation;
    use appletheia::application::aggregate::SerializedAggregate;
    use appletheia::domain::{AggregateId, Event};
    use banking_iam_domain::OrganizationError;
    use std::sync::{Arc, Mutex};

    use appletheia::application::aggregate::AggregateRef;
    use appletheia::application::authorization::{
        AuthorizationPlan, PrincipalRequirement, Relation, RelationshipRequirement,
    };
    use appletheia::application::command::CommandHandler;
    use appletheia::application::object_storage::{
        ObjectBucketName, ObjectChecksum, ObjectChecksumAlgorithm, ObjectChecksumValue,
        ObjectContentLength, ObjectContentType, ObjectContentTypes, ObjectUploadExpiresIn,
        ObjectUploadHeaders, ObjectUploadSigner, ObjectUploadSignerError,
        ObjectUploadSigningRequest, SignedObjectUpload, SignedObjectUploadUrl,
    };

    use appletheia::application::repository::{Repository, RepositoryError};
    use appletheia::application::request_context::{
        CorrelationId, MessageId, Principal, RequestContext,
    };
    use appletheia::application::unit_of_work::{UnitOfWork, UnitOfWorkError};
    use appletheia::domain::Aggregate;
    use banking_iam_domain::{
        Organization, OrganizationDisplayName, OrganizationHandle, OrganizationId,
        OrganizationOwner, UserId,
    };
    use jiff::SignedDuration;
    use uuid::Uuid;

    use super::{
        OrganizationPreparePictureUploadCommand, OrganizationPreparePictureUploadCommandHandler,
        OrganizationPreparePictureUploadCommandHandlerConfig,
        OrganizationPreparePictureUploadCommandHandlerError,
        OrganizationPreparePictureUploadOutput,
    };

    #[derive(Default)]
    struct TestUow;

    impl UnitOfWork for TestUow {
        async fn commit(self) -> Result<(), UnitOfWorkError> {
            Ok(())
        }

        async fn rollback(self) -> Result<(), UnitOfWorkError> {
            Ok(())
        }
    }

    #[derive(Clone, Default)]
    struct TestRepository {
        organization: Arc<Mutex<Option<Organization>>>,
    }

    impl TestRepository {
        fn copy_aggregate<S: Aggregate, T: Aggregate>(source: &S) -> T {
            let mut restored = SerializedAggregate::try_from_aggregate(source)
                .expect("test aggregate should serialize")
                .try_to_aggregate::<T>()
                .expect("test aggregate types should match");
            for event in source.uncommitted_events() {
                let id = T::Id::try_from_uuid(event.aggregate_id().value()).unwrap();
                let payload =
                    serde_json::from_value(serde_json::to_value(event.payload()).unwrap()).unwrap();
                restored
                    .core_mut()
                    .record_uncommitted_event(Event::from_persisted(
                        event.id(),
                        id,
                        event.aggregate_version(),
                        payload,
                        event.occurred_at(),
                    ));
            }
            restored
        }

        fn new(organization: Organization) -> Self {
            Self {
                organization: Arc::new(Mutex::new(Some(organization))),
            }
        }
    }

    impl Repository for TestRepository {
        type Uow = TestUow;

        async fn read<A: Aggregate>(
            &self,
            _uow: &mut Self::Uow,
            id: A::Id,
        ) -> Result<A, RepositoryError<A>> {
            self.organization
                .lock()
                .expect("lock")
                .as_ref()
                .map(|stored| Self::copy_aggregate::<_, A>(stored))
                .ok_or_else(|| RepositoryError::NotFound {
                    aggregate_type: A::TYPE,
                    aggregate_id: id,
                })
        }

        async fn read_shared<A: Aggregate>(
            &self,
            _uow: &mut Self::Uow,
            id: A::Id,
        ) -> Result<A, RepositoryError<A>> {
            self.organization
                .lock()
                .expect("lock")
                .as_ref()
                .map(|stored| Self::copy_aggregate::<_, A>(stored))
                .ok_or_else(|| RepositoryError::NotFound {
                    aggregate_type: A::TYPE,
                    aggregate_id: id,
                })
        }

        async fn read_at_version<A: Aggregate>(
            &self,
            _uow: &mut Self::Uow,
            id: A::Id,
            _at: appletheia::domain::AggregateVersion,
        ) -> Result<A, RepositoryError<A>> {
            self.organization
                .lock()
                .expect("lock")
                .as_ref()
                .map(|stored| Self::copy_aggregate::<_, A>(stored))
                .ok_or_else(|| RepositoryError::NotFound {
                    aggregate_type: A::TYPE,
                    aggregate_id: id,
                })
        }

        async fn find_by_unique_value<A: Aggregate>(
            &self,
            _uow: &mut Self::Uow,
            _unique_key: appletheia::domain::UniqueKey,
            _unique_value: &appletheia::domain::UniqueValue,
        ) -> Result<Option<A>, RepositoryError<A>> {
            Ok(None)
        }

        async fn find_shared_by_unique_value<A: Aggregate>(
            &self,
            _uow: &mut Self::Uow,
            _unique_key: appletheia::domain::UniqueKey,
            _unique_value: &appletheia::domain::UniqueValue,
        ) -> Result<Option<A>, RepositoryError<A>> {
            Ok(None)
        }

        async fn save<A: Aggregate>(
            &self,
            _uow: &mut Self::Uow,
            _request_context: &RequestContext,
            aggregate: &mut A,
        ) -> Result<(), RepositoryError<A>> {
            *self.organization.lock().expect("lock") =
                Some(Self::copy_aggregate::<_, Organization>(aggregate));
            Ok(())
        }
    }

    #[derive(Clone)]
    struct TestObjectUploadSigner {
        request: Arc<Mutex<Option<ObjectUploadSigningRequest>>>,
        signed_upload: SignedObjectUpload,
    }

    impl TestObjectUploadSigner {
        fn new(signed_upload: SignedObjectUpload) -> Self {
            Self {
                request: Arc::new(Mutex::new(None)),
                signed_upload,
            }
        }
    }

    impl ObjectUploadSigner for TestObjectUploadSigner {
        async fn sign(
            &self,
            request: ObjectUploadSigningRequest,
        ) -> Result<SignedObjectUpload, ObjectUploadSignerError> {
            *self.request.lock().expect("lock") = Some(request);
            Ok(self.signed_upload.clone())
        }
    }

    fn request_context() -> RequestContext {
        RequestContext::new(
            CorrelationId::from(Uuid::now_v7()),
            MessageId::new(),
            Principal::Authenticated {
                subject: AggregateRef::new(
                    appletheia::application::aggregate::AggregateTypeOwned::try_from("user")
                        .expect("aggregate type should be valid"),
                    appletheia::application::aggregate::AggregateIdValue::from(Uuid::now_v7()),
                ),
            },
        )
        .expect("request context should be valid")
    }

    fn organization() -> Organization {
        let mut organization = Organization::new();
        organization
            .create(
                OrganizationOwner::User(UserId::new()),
                OrganizationHandle::try_from("acme-labs").expect("handle should be valid"),
                OrganizationDisplayName::try_from("Acme Labs")
                    .expect("display name should be valid"),
            )
            .expect("organization should create");
        organization
    }

    fn signed_upload(expires_in: ObjectUploadExpiresIn) -> SignedObjectUpload {
        SignedObjectUpload::new(
            appletheia::application::object_storage::ObjectUploadMethod::Put,
            SignedObjectUploadUrl::try_from("https://storage.example.com/upload")
                .expect("signed URL should be valid"),
            expires_in,
            ObjectUploadHeaders::default(),
        )
    }

    fn checksum() -> ObjectChecksum {
        ObjectChecksum::new(
            ObjectChecksumAlgorithm::Md5,
            ObjectChecksumValue::new("kAFQmDzST7DWlj99KOF/cg==".to_owned())
                .expect("checksum should be valid"),
        )
    }

    fn allowed_content_types() -> ObjectContentTypes {
        ObjectContentTypes::from([
            ObjectContentType::png(),
            ObjectContentType::jpeg(),
            ObjectContentType::webp(),
        ])
    }

    #[test]
    fn authorization_plan_requires_organization_profile_editor_relationship() {
        let repository = TestRepository::new(organization());
        let expires_in = ObjectUploadExpiresIn::new(SignedDuration::from_mins(10))
            .expect("expiration should be valid");
        let handler = OrganizationPreparePictureUploadCommandHandler::new(
            repository,
            TestObjectUploadSigner::new(signed_upload(expires_in)),
            OrganizationPreparePictureUploadCommandHandlerConfig::new(
                ObjectBucketName::new("pictures".to_owned()).expect("bucket name should be valid"),
                expires_in,
                ObjectContentLength::new(5 * 1024 * 1024),
                allowed_content_types(),
            ),
        );
        let organization_id = OrganizationId::new();

        let plan = handler
            .authorization_plan(&OrganizationPreparePictureUploadCommand {
                organization_id,
                content_type: ObjectContentType::png(),
                content_length: ObjectContentLength::new(1024),
                checksum: checksum(),
            })
            .expect("authorization plan should build");

        assert_eq!(
            plan,
            AuthorizationPlan::OnlyPrincipals(vec![
                PrincipalRequirement::AuthenticatedWithRelationship(
                    RelationshipRequirement::check::<Organization>(
                        organization_id,
                        OrganizationAdminRelation::REF,
                    )
                ),
            ])
        );
    }

    #[tokio::test]
    async fn handle_returns_picture_ref_and_signed_upload() {
        let organization = organization();
        let organization_id = organization.aggregate_id();
        let repository = TestRepository::new(organization);
        let expires_in = ObjectUploadExpiresIn::new(SignedDuration::from_mins(10))
            .expect("expiration should be valid");
        let signer = TestObjectUploadSigner::new(signed_upload(expires_in));
        let signer_requests = signer.request.clone();
        let handler = OrganizationPreparePictureUploadCommandHandler::new(
            repository,
            signer,
            OrganizationPreparePictureUploadCommandHandlerConfig::new(
                ObjectBucketName::new("pictures".to_owned()).expect("bucket name should be valid"),
                expires_in,
                ObjectContentLength::new(5 * 1024 * 1024),
                allowed_content_types(),
            ),
        );
        let mut uow = TestUow;

        let output = handler
            .handle(
                &mut uow,
                &request_context(),
                &OrganizationPreparePictureUploadCommand {
                    organization_id,
                    content_type: ObjectContentType::png(),
                    content_length: ObjectContentLength::new(1024),
                    checksum: checksum(),
                },
            )
            .await
            .expect("command should succeed");

        let OrganizationPreparePictureUploadOutput {
            picture,
            signed_upload: output_signed_upload,
        } = output;
        let request = signer_requests
            .lock()
            .expect("lock")
            .clone()
            .expect("signer should receive request");

        assert_eq!(*output_signed_upload, signed_upload(expires_in));
        assert_eq!(request.bucket_name().as_str(), "pictures");
        assert_eq!(request.content_type().as_str(), "image/png");
        assert_eq!(
            request.content_length().map(|value| value.value()),
            Some(1024)
        );
        assert_eq!(request.expires_in(), expires_in);
        assert_eq!(request.checksum(), Some(&checksum()));
        assert_eq!(
            picture.as_object_name().map(|value| value.value()),
            Some(request.object_name().as_str())
        );
        let expected_prefix = format!("organizations/{organization_id}/pictures/");
        assert!(request.object_name().as_str().starts_with(&expected_prefix));
        let picture_id = request
            .object_name()
            .as_str()
            .strip_prefix(&expected_prefix)
            .expect("object name should have organization picture prefix");
        Uuid::parse_str(picture_id).expect("picture ID should be a UUID");
    }

    #[tokio::test]
    async fn handle_rejects_deleted_organization() {
        let mut organization = organization();
        organization
            .delete()
            .expect("organization should be deleted");
        let organization_id = organization.aggregate_id();
        let repository = TestRepository::new(organization);
        let expires_in = ObjectUploadExpiresIn::new(SignedDuration::from_mins(10))
            .expect("expiration should be valid");
        let handler = OrganizationPreparePictureUploadCommandHandler::new(
            repository,
            TestObjectUploadSigner::new(signed_upload(expires_in)),
            OrganizationPreparePictureUploadCommandHandlerConfig::new(
                ObjectBucketName::new("pictures".to_owned()).expect("bucket name should be valid"),
                expires_in,
                ObjectContentLength::new(5 * 1024 * 1024),
                allowed_content_types(),
            ),
        );
        let mut uow = TestUow;

        let error = handler
            .handle(
                &mut uow,
                &request_context(),
                &OrganizationPreparePictureUploadCommand {
                    organization_id,
                    content_type: ObjectContentType::png(),
                    content_length: ObjectContentLength::new(1024),
                    checksum: checksum(),
                },
            )
            .await
            .expect_err("deleted organization should be rejected");

        assert!(matches!(
            error,
            OrganizationPreparePictureUploadCommandHandlerError::Organization(
                OrganizationError::Deleted
            )
        ));
    }

    #[tokio::test]
    async fn handle_rejects_content_length_over_maximum() {
        let organization = organization();
        let organization_id = organization.aggregate_id();
        let repository = TestRepository::new(organization);
        let expires_in = ObjectUploadExpiresIn::new(SignedDuration::from_mins(10))
            .expect("expiration should be valid");
        let handler = OrganizationPreparePictureUploadCommandHandler::new(
            repository,
            TestObjectUploadSigner::new(signed_upload(expires_in)),
            OrganizationPreparePictureUploadCommandHandlerConfig::new(
                ObjectBucketName::new("pictures".to_owned()).expect("bucket name should be valid"),
                expires_in,
                ObjectContentLength::new(512),
                allowed_content_types(),
            ),
        );
        let mut uow = TestUow;

        let error = handler
            .handle(
                &mut uow,
                &request_context(),
                &OrganizationPreparePictureUploadCommand {
                    organization_id,
                    content_type: ObjectContentType::png(),
                    content_length: ObjectContentLength::new(1024),
                    checksum: checksum(),
                },
            )
            .await
            .expect_err("oversized content should be rejected");

        assert!(matches!(
            error,
            OrganizationPreparePictureUploadCommandHandlerError::ContentLengthTooLarge
        ));
    }

    #[tokio::test]
    async fn handle_rejects_disallowed_content_type() {
        let organization = organization();
        let organization_id = organization.aggregate_id();
        let repository = TestRepository::new(organization);
        let expires_in = ObjectUploadExpiresIn::new(SignedDuration::from_mins(10))
            .expect("expiration should be valid");
        let handler = OrganizationPreparePictureUploadCommandHandler::new(
            repository,
            TestObjectUploadSigner::new(signed_upload(expires_in)),
            OrganizationPreparePictureUploadCommandHandlerConfig::new(
                ObjectBucketName::new("pictures".to_owned()).expect("bucket name should be valid"),
                expires_in,
                ObjectContentLength::new(5 * 1024 * 1024),
                allowed_content_types(),
            ),
        );
        let mut uow = TestUow;

        let error = handler
            .handle(
                &mut uow,
                &request_context(),
                &OrganizationPreparePictureUploadCommand {
                    organization_id,
                    content_type: ObjectContentType::try_from("image/gif")
                        .expect("content type should be valid"),
                    content_length: ObjectContentLength::new(1024),
                    checksum: checksum(),
                },
            )
            .await
            .expect_err("disallowed content type should be rejected");

        assert!(matches!(
            error,
            OrganizationPreparePictureUploadCommandHandlerError::ContentTypeNotAllowed
        ));
    }
}
