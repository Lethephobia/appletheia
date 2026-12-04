use banking_iam_application::{UserIdentityReadModel, UserIdentityReadModelId};
use banking_iam_domain::{UserId, UserIdentityProvider, UserIdentitySubject};
use banking_shared_kernel_domain::contact::Email;
use sqlx::FromRow;
use uuid::Uuid;

use super::pg_user_identity_row_error::PgUserIdentityRowError;

#[derive(FromRow)]
pub(super) struct PgUserIdentityRow {
    id: Uuid,
    #[sqlx(try_from = "Uuid")]
    user_id: UserId,
    provider: String,
    subject: String,
    email: Option<String>,
}

impl TryFrom<PgUserIdentityRow> for UserIdentityReadModel {
    type Error = PgUserIdentityRowError;

    fn try_from(row: PgUserIdentityRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: UserIdentityReadModelId::try_from(row.id)?,
            user_id: row.user_id,
            provider: UserIdentityProvider::try_from(row.provider)?,
            subject: UserIdentitySubject::try_from(row.subject)?,
            email: row.email.map(Email::try_from).transpose()?,
        })
    }
}
