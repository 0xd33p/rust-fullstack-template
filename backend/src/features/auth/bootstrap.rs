use sqlx::PgPool;
use uuid::Uuid;

use super::model::UserRole;
use super::{password, repo};

#[derive(Debug, thiserror::Error)]
pub enum BootstrapError {
    #[error(
        "`ADMIN_EMAIL` ({email}) already belongs to an account that is not an admin; use another address or promote it in the database"
    )]
    EmailHasNoAdminRole { email: String },
    #[error("could not hash the admin password: {0}")]
    Hash(String),
    #[error("background task failed: {0}")]
    Join(#[from] tokio::task::JoinError),
    #[error("database error while creating the first admin: {0}")]
    Db(#[from] sqlx::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bootstrapped {
    Created,
    AlreadyPresent,
}

pub async fn ensure_admin(
    db: &PgPool,
    email: &str,
    password: String,
) -> Result<Bootstrapped, BootstrapError> {
    let hash = tokio::task::spawn_blocking(move || password::hash(&password))
        .await?
        .map_err(|e| BootstrapError::Hash(e.to_string()))?;
    if repo::insert_admin_if_absent(db, Uuid::now_v7(), email, &hash).await? {
        return Ok(Bootstrapped::Created);
    }
    match repo::find_user_by_email(db, email).await? {
        Some(user) if user.role == UserRole::Admin => Ok(Bootstrapped::AlreadyPresent),
        _ => Err(BootstrapError::EmailHasNoAdminRole {
            email: email.to_owned(),
        }),
    }
}
