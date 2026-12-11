use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use super::model::{Task, TaskStatus};

pub(crate) const DEFAULT_PAGE_SIZE: u32 = 20;

fn not_blank(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        return Err(ValidationError::new("blank").with_message("must not be blank".into()));
    }
    Ok(())
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub(crate) struct CreateTaskRequest {
    #[validate(
        length(max = 200, message = "must be at most 200 characters"),
        custom(function = "not_blank")
    )]
    pub(crate) title: String,
    #[validate(length(max = 5000, message = "must be at most 5000 characters"))]
    #[serde(default)]
    pub(crate) description: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
#[schema(
    description = "Partial update. `version` is mandatory: it is the version the client last saw."
)]
pub(crate) struct UpdateTaskRequest {
    #[validate(range(min = 1, message = "must be a positive integer"))]
    pub(crate) version: i32,
    #[validate(
        length(max = 200, message = "must be at most 200 characters"),
        custom(function = "not_blank")
    )]
    pub(crate) title: Option<String>,
    #[validate(length(max = 5000, message = "must be at most 5000 characters"))]
    pub(crate) description: Option<String>,
    pub(crate) status: Option<TaskStatus>,
}

#[derive(Debug, Deserialize, Validate, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct ListQuery {
    #[validate(range(min = 1, max = 100, message = "must be between 1 and 100"))]
    #[doc = "Page size (1-100, default 20)."]
    pub(crate) limit: Option<u32>,
    #[doc = "`next_cursor` from the previous page."]
    pub(crate) cursor: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct TaskResponse {
    pub(crate) id: Uuid,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) status: TaskStatus,
    #[doc = "Send back in `PATCH` to detect concurrent edits."]
    pub(crate) version: i32,
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    pub(crate) created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    pub(crate) updated_at: OffsetDateTime,
}

impl From<Task> for TaskResponse {
    fn from(t: Task) -> Self {
        Self {
            id: t.id,
            title: t.title,
            description: t.description,
            status: t.status,
            version: t.version,
            created_at: t.created_at,
            updated_at: t.updated_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct TaskListResponse {
    pub(crate) items: Vec<TaskResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[doc = "Absent on the last page."]
    pub(crate) next_cursor: Option<Uuid>,
}
