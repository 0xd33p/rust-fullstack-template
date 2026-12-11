use uuid::Uuid;

use super::dto::{CreateTaskRequest, DEFAULT_PAGE_SIZE, UpdateTaskRequest};
use super::error::TaskError;
use super::model::{Task, TaskPatch};
use super::repo;
use crate::state::AppState;

pub(super) async fn create(
    state: &AppState,
    user_id: Uuid,
    req: CreateTaskRequest,
) -> Result<Task, TaskError> {
    Ok(repo::insert(
        &state.db,
        Uuid::now_v7(),
        user_id,
        req.title.trim(),
        &req.description,
    )
    .await?)
}

pub(super) async fn get(state: &AppState, user_id: Uuid, id: Uuid) -> Result<Task, TaskError> {
    repo::get(&state.db, user_id, id)
        .await?
        .ok_or(TaskError::NotFound)
}

pub(super) async fn list(
    state: &AppState,
    user_id: Uuid,
    cursor: Option<Uuid>,
    limit: Option<u32>,
) -> Result<(Vec<Task>, Option<Uuid>), TaskError> {
    let limit = i64::from(limit.unwrap_or(DEFAULT_PAGE_SIZE));
    let mut rows = repo::list(&state.db, user_id, cursor, limit.saturating_add(1)).await?;
    let has_more = i64::try_from(rows.len()).is_ok_and(|n| n > limit);
    if has_more {
        rows.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    }
    let next = if has_more {
        rows.last().map(|t| t.id)
    } else {
        None
    };
    Ok((rows, next))
}

pub(super) async fn update(
    state: &AppState,
    user_id: Uuid,
    id: Uuid,
    req: UpdateTaskRequest,
) -> Result<Task, TaskError> {
    let patch = TaskPatch {
        title: req.title.as_deref().map(str::trim),
        description: req.description.as_deref(),
        status: req.status,
    };
    let updated = repo::update(&state.db, user_id, id, req.version, patch).await?;
    if let Some(task) = updated {
        return Ok(task);
    }
    match repo::get(&state.db, user_id, id).await? {
        Some(current) => Err(TaskError::VersionConflict {
            current: current.version,
        }),
        None => Err(TaskError::NotFound),
    }
}

pub(super) async fn delete(state: &AppState, user_id: Uuid, id: Uuid) -> Result<(), TaskError> {
    if repo::delete(&state.db, user_id, id).await? {
        Ok(())
    } else {
        Err(TaskError::NotFound)
    }
}
