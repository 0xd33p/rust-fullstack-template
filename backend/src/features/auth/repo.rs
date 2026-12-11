use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use super::extractor::AuthUser;
use super::model::{User, UserRole};

pub(super) async fn insert_user(
    db: &PgPool,
    id: Uuid,
    email: &str,
    password_hash: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as!(
        User,
        "INSERT INTO users (id, email, password_hash) VALUES ($1, $2, $3)
         RETURNING id, email, password_hash, role AS \"role: UserRole\", created_at",
        id,
        email,
        password_hash
    )
    .fetch_one(db)
    .await
}

pub(super) async fn find_user_by_email(
    db: &PgPool,
    email: &str,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        "SELECT id, email, password_hash, role AS \"role: UserRole\", created_at FROM users WHERE email = $1",
        email
    )
    .fetch_optional(db)
    .await
}

pub(super) async fn insert_session(
    db: &PgPool,
    token_hash: &[u8],
    user_id: Uuid,
    expires_at: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES ($1, $2, $3)",
        token_hash,
        user_id,
        expires_at
    )
    .execute(db)
    .await?;
    Ok(())
}

pub(super) async fn find_user_by_session(
    db: &PgPool,
    token_hash: &[u8],
) -> Result<Option<AuthUser>, sqlx::Error> {
    sqlx::query_as!(
        AuthUser,
        "SELECT u.id, u.email FROM sessions s JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = $1 AND s.expires_at > now()",
        token_hash
    )
    .fetch_optional(db)
    .await
}

pub(super) async fn delete_session(db: &PgPool, token_hash: &[u8]) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM sessions WHERE token_hash = $1", token_hash)
        .execute(db)
        .await?;
    Ok(())
}

pub(super) async fn delete_expired_sessions(db: &PgPool) -> Result<u64, sqlx::Error> {
    let done = sqlx::query!("DELETE FROM sessions WHERE expires_at <= now()")
        .execute(db)
        .await?;
    Ok(done.rows_affected())
}

pub(super) async fn insert_admin_if_absent(
    db: &PgPool,
    id: Uuid,
    email: &str,
    password_hash: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "INSERT INTO users (id, email, password_hash, role) VALUES ($1, $2, $3, 'admin')
         ON CONFLICT (email) DO NOTHING",
        id,
        email,
        password_hash
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}
