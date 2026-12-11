use crate::error::AppError;

#[derive(Debug, thiserror::Error)]
pub(crate) enum TaskError {
    #[error("task not found")]
    NotFound,
    #[error("task was modified concurrently (current version {current})")]
    VersionConflict { current: i32 },
    #[error(transparent)]
    Db(#[from] sqlx::Error),
}

impl From<TaskError> for AppError {
    fn from(e: TaskError) -> Self {
        match e {
            TaskError::NotFound => Self::NotFound {
                code: "task.not_found",
            },
            TaskError::VersionConflict { current } => Self::Conflict {
                code: "task.version_conflict",
                detail: format!(
                    "The task changed since you loaded it (current version is {current}). \
                     Reload it and apply your change again."
                ),
            },
            TaskError::Db(e) => Self::from(e),
        }
    }
}
