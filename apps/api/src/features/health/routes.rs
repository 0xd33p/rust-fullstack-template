use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Serialize, ToSchema)]
#[doc = "Body of a successful probe."]
pub(super) struct HealthResponse {
    #[doc = "Always `ok`."]
    pub(super) status: &'static str,
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(liveness))
        .routes(routes!(readiness))
}

#[utoipa::path(get, path = "/healthz", tag = "health", summary = "Process is up (does not touch dependencies).",
    responses((status = 200, body = HealthResponse)))]
async fn liveness() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[utoipa::path(get, path = "/readyz", tag = "health", summary = "Process can serve traffic (database reachable).",
    responses(
        (status = 200, body = HealthResponse),
        (status = 503, body = crate::error::Problem, content_type = "application/problem+json"),
    ))]
async fn readiness(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<HealthResponse>, AppError> {
    sqlx::query("SELECT 1").execute(&state.db).await?;
    Ok(Json(HealthResponse { status: "ok" }))
}
