use time::OffsetDateTime;
use uuid::Uuid;

use super::error::AuthError;
use super::model::User;
use super::{password, repo, token};
use crate::state::AppState;

pub(super) struct Authenticated {
    pub(super) user: User,
    pub(super) token: String,
}

fn normalise_email(raw: &str) -> String {
    raw.trim().to_lowercase()
}

async fn hash_blocking(password: String) -> Result<String, AuthError> {
    tokio::task::spawn_blocking(move || password::hash(&password)).await?
}

async fn verify_blocking(password: String, stored: String) -> Result<bool, AuthError> {
    tokio::task::spawn_blocking(move || password::verify(&password, &stored)).await?
}

async fn start_session(state: &AppState, user: User) -> Result<Authenticated, AuthError> {
    let new = token::generate()?;
    let expires_at = OffsetDateTime::now_utc()
        .checked_add(state.config.session_ttl)
        .ok_or(AuthError::ExpiryOverflow)?;
    repo::insert_session(&state.db, &new.hash, user.id, expires_at).await?;
    Ok(Authenticated {
        user,
        token: new.raw,
    })
}

pub(super) async fn register(
    state: &AppState,
    email: &str,
    password: String,
) -> Result<Authenticated, AuthError> {
    let email = normalise_email(email);
    let hash = hash_blocking(password).await?;
    let user = match repo::insert_user(&state.db, Uuid::now_v7(), &email, &hash).await {
        Ok(user) => user,
        Err(e)
            if e.as_database_error()
                .is_some_and(sqlx::error::DatabaseError::is_unique_violation) =>
        {
            return Err(AuthError::EmailTaken);
        }
        Err(e) => return Err(e.into()),
    };
    start_session(state, user).await
}

pub(super) async fn login(
    state: &AppState,
    email: &str,
    password: String,
) -> Result<Authenticated, AuthError> {
    let email = normalise_email(email);
    let Some(user) = repo::find_user_by_email(&state.db, &email).await? else {
        hash_blocking(password).await?;
        return Err(AuthError::InvalidCredentials);
    };
    if !verify_blocking(password, user.password_hash.clone()).await? {
        return Err(AuthError::InvalidCredentials);
    }
    let purged = repo::delete_expired_sessions(&state.db).await?;
    if purged > 0 {
        tracing::debug!(purged, "expired sessions removed");
    }
    start_session(state, user).await
}

pub(super) async fn logout(state: &AppState, raw_token: &str) -> Result<(), AuthError> {
    repo::delete_session(&state.db, &token::hash_raw(raw_token)).await?;
    Ok(())
}

pub(super) async fn authenticate(
    state: &AppState,
    raw_token: &str,
) -> Result<super::AuthUser, AuthError> {
    repo::find_user_by_session(&state.db, &token::hash_raw(raw_token))
        .await?
        .ok_or(AuthError::Unauthenticated)
}
