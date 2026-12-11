use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use super::dto::{CreateTaskRequest, ListQuery, TaskListResponse, TaskResponse, UpdateTaskRequest};
use super::service;
use crate::error::{AppError, Problem};
use crate::extract::{AppPath, ValidatedJson, ValidatedQuery};
use crate::features::auth::AuthUser;
use crate::state::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_tasks, create_task))
        .routes(routes!(get_task, update_task, delete_task))
}

#[utoipa::path(get, path = "/tasks", tag = "tasks", summary = "List the caller's tasks, newest first.", security(("session" = [])),
    params(ListQuery),
    responses(
        (status = 200, body = TaskListResponse),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    ))]
async fn list_tasks(
    user: AuthUser,
    State(state): State<AppState>,
    ValidatedQuery(q): ValidatedQuery<ListQuery>,
) -> Result<Json<TaskListResponse>, AppError> {
    let (rows, next_cursor) = service::list(&state, user.id, q.cursor, q.limit).await?;
    Ok(Json(TaskListResponse {
        items: rows.into_iter().map(TaskResponse::from).collect(),
        next_cursor,
    }))
}

#[utoipa::path(post, path = "/tasks", tag = "tasks", summary = "Create a task.", security(("session" = [])),
    request_body = CreateTaskRequest,
    responses(
        (status = 201, body = TaskResponse),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    ))]
async fn create_task(
    user: AuthUser,
    State(state): State<AppState>,
    ValidatedJson(req): ValidatedJson<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskResponse>), AppError> {
    let task = service::create(&state, user.id, req).await?;
    Ok((StatusCode::CREATED, Json(task.into())))
}

#[utoipa::path(get, path = "/tasks/{id}", tag = "tasks", summary = "Fetch one task.", security(("session" = [])),
    params(("id" = Uuid, Path, description = "Task id")),
    responses(
        (status = 200, body = TaskResponse),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    ))]
async fn get_task(
    user: AuthUser,
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
) -> Result<Json<TaskResponse>, AppError> {
    Ok(Json(service::get(&state, user.id, id).await?.into()))
}

#[utoipa::path(patch, path = "/tasks/{id}", tag = "tasks", summary = "Partially update a task. Fails with 409 if `version` is stale.", security(("session" = [])),
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = UpdateTaskRequest,
    responses(
        (status = 200, body = TaskResponse),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    ))]
async fn update_task(
    user: AuthUser,
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
    ValidatedJson(req): ValidatedJson<UpdateTaskRequest>,
) -> Result<Json<TaskResponse>, AppError> {
    Ok(Json(
        service::update(&state, user.id, id, req).await?.into(),
    ))
}

#[utoipa::path(delete, path = "/tasks/{id}", tag = "tasks", summary = "Delete a task.", security(("session" = [])),
    params(("id" = Uuid, Path, description = "Task id")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    ))]
async fn delete_task(
    user: AuthUser,
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
) -> Result<StatusCode, AppError> {
    service::delete(&state, user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
