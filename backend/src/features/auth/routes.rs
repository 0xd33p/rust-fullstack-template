use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::dto::{LoginRequest, RegisterRequest, UserResponse};
use super::{AuthUser, service};
use crate::error::{AppError, Problem};
use crate::extract::ValidatedJson;
use crate::state::AppState;

pub(super) const SESSION_COOKIE: &str = "session";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(register))
        .routes(routes!(login))
        .routes(routes!(logout))
        .routes(routes!(me))
}

fn session_cookie(state: &AppState, token: String) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, token))
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(state.config.cookie_secure)
        .path("/")
        .max_age(state.config.session_ttl)
        .build()
}

#[utoipa::path(post, path = "/auth/register", tag = "auth", summary = "Create an account and start a session.",
    request_body = RegisterRequest,
    responses(
        (status = 201, body = UserResponse, description = "Account created; session cookie set"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    ))]
async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    ValidatedJson(req): ValidatedJson<RegisterRequest>,
) -> Result<(StatusCode, CookieJar, Json<UserResponse>), AppError> {
    let auth = service::register(&state, &req.email, req.password).await?;
    let jar = jar.add(session_cookie(&state, auth.token));
    Ok((StatusCode::CREATED, jar, Json(auth.user.into())))
}

#[utoipa::path(post, path = "/auth/login", tag = "auth", summary = "Verify credentials and start a session.",
    request_body = LoginRequest,
    responses(
        (status = 200, body = UserResponse, description = "Session cookie set"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    ))]
async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    ValidatedJson(req): ValidatedJson<LoginRequest>,
) -> Result<(CookieJar, Json<UserResponse>), AppError> {
    let auth = service::login(&state, &req.email, req.password).await?;
    let jar = jar.add(session_cookie(&state, auth.token));
    Ok((jar, Json(auth.user.into())))
}

#[utoipa::path(post, path = "/auth/logout", tag = "auth", summary = "End the current session. Idempotent: succeeds even without a session.",
    responses((status = 204, description = "Session ended")))]
async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(StatusCode, CookieJar), AppError> {
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        service::logout(&state, cookie.value()).await?;
    }
    let removal = Cookie::build((SESSION_COOKIE, "")).path("/").build();
    Ok((StatusCode::NO_CONTENT, jar.remove(removal)))
}

#[utoipa::path(get, path = "/auth/me", tag = "auth", summary = "The currently authenticated user.",
    security(("session" = [])),
    responses(
        (status = 200, body = UserResponse),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    ))]
async fn me(user: AuthUser, State(state): State<AppState>) -> Result<Json<UserResponse>, AppError> {
    let found = super::repo::find_user_by_email(&state.db, &user.email).await?;
    let found = found.ok_or(AppError::Unauthorized {
        code: "auth.unauthenticated",
    })?;
    Ok(Json(found.into()))
}
