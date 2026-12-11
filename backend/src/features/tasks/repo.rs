use sqlx::PgPool;
use uuid::Uuid;

use super::model::{Task, TaskStatus};

pub(super) async fn insert(
    db: &PgPool,
    id: Uuid,
    user_id: Uuid,
    title: &str,
    description: &str,
) -> Result<Task, sqlx::Error> {
    sqlx::query_as!(
        Task,
        r#"INSERT INTO tasks (id, user_id, title, description) VALUES ($1, $2, $3, $4)
           RETURNING id, title, description, status AS "status: TaskStatus", version,
                     created_at, updated_at"#,
        id,
        user_id,
        title,
        description
    )
    .fetch_one(db)
    .await
}

pub(super) async fn get(db: &PgPool, user_id: Uuid, id: Uuid) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as!(
        Task,
        r#"SELECT id, title, description, status AS "status: TaskStatus", version,
                  created_at, updated_at
           FROM tasks WHERE id = $1 AND user_id = $2"#,
        id,
        user_id
    )
    .fetch_optional(db)
    .await
}

pub(super) async fn list(
    db: &PgPool,
    user_id: Uuid,
    cursor: Option<Uuid>,
    limit: i64,
) -> Result<Vec<Task>, sqlx::Error> {
    sqlx::query_as!(
        Task,
        r#"SELECT id, title, description, status AS "status: TaskStatus", version,
                  created_at, updated_at
           FROM tasks
           WHERE user_id = $1 AND ($2::uuid IS NULL OR id < $2)
           ORDER BY id DESC LIMIT $3"#,
        user_id,
        cursor,
        limit
    )
    .fetch_all(db)
    .await
}

pub(super) async fn update(
    db: &PgPool,
    user_id: Uuid,
    id: Uuid,
    expected_version: i32,
    title: Option<&str>,
    description: Option<&str>,
    status: Option<TaskStatus>,
) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as!(
        Task,
        r#"UPDATE tasks SET
               title = COALESCE($4, title),
               description = COALESCE($5, description),
               status = COALESCE($6, status),
               version = version + 1,
               updated_at = now()
           WHERE id = $1 AND user_id = $2 AND version = $3
           RETURNING id, title, description, status AS "status: TaskStatus", version,
                     created_at, updated_at"#,
        id,
        user_id,
        expected_version,
        title,
        description,
        status as Option<TaskStatus>
    )
    .fetch_optional(db)
    .await
}

pub(super) async fn delete(db: &PgPool, user_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
    let done = sqlx::query!(
        "DELETE FROM tasks WHERE id = $1 AND user_id = $2",
        id,
        user_id
    )
    .execute(db)
    .await?;
    Ok(done.rows_affected() > 0)
}
