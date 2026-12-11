use std::error::Error as StdError;
use std::fmt::Write as _;
use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use super::problem::{FieldError, Problem};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("bad request ({code}): {detail}")]
    BadRequest { code: &'static str, detail: String },
    #[error("request body too large")]
    TooLarge,
    #[error("validation failed for {} field(s)", .0.len())]
    Validation(Vec<FieldError>),
    #[error("unauthorized ({code})")]
    Unauthorized { code: &'static str },
    #[error("not found ({code})")]
    NotFound { code: &'static str },
    #[error("conflict ({code}): {detail}")]
    Conflict { code: &'static str, detail: String },
    #[error("service unavailable ({code})")]
    Unavailable {
        code: &'static str,
        #[source]
        source: Box<dyn StdError + Send + Sync>,
    },
    #[error("internal error")]
    Internal(#[source] Box<dyn StdError + Send + Sync>),
}

#[derive(Debug)]
pub(super) struct ErrorReport {
    pub(super) problem: Problem,
    pub(super) chain: Option<String>,
}

impl AppError {
    pub fn internal(e: impl StdError + Send + Sync + 'static) -> Self {
        Self::Internal(Box::new(e))
    }

    pub(super) fn problem(&self) -> Problem {
        match self {
            Self::BadRequest { code, detail } => Problem::new(
                StatusCode::BAD_REQUEST,
                code,
                "Bad request",
                Some(detail.clone()),
            ),
            Self::TooLarge => Problem::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "request.too_large",
                "Request body too large",
                Some("The request body exceeds the 64 KiB limit.".to_owned()),
            ),
            Self::Validation(errors) => Problem::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "request.validation_failed",
                "Validation failed",
                Some("One or more fields are invalid.".to_owned()),
            )
            .with_errors(errors.clone()),
            Self::Unauthorized { code } => Problem::new(
                StatusCode::UNAUTHORIZED,
                code,
                "Authentication required",
                Some("Missing, expired or invalid credentials.".to_owned()),
            ),
            Self::NotFound { code } => Problem::new(
                StatusCode::NOT_FOUND,
                code,
                "Not found",
                Some("The requested resource does not exist.".to_owned()),
            ),
            Self::Conflict { code, detail } => {
                Problem::new(StatusCode::CONFLICT, code, "Conflict", Some(detail.clone()))
            }
            Self::Unavailable { code, .. } => Problem::new(
                StatusCode::SERVICE_UNAVAILABLE,
                code,
                "Service unavailable",
                None,
            ),
            Self::Internal(_) => Problem::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "Internal server error",
                None,
            ),
        }
    }

    fn cause_chain(&self) -> Option<String> {
        match self {
            Self::Unavailable { .. } | Self::Internal(_) => Some(render_chain(self)),
            _ => None,
        }
    }
}

pub(super) fn render_chain(e: &dyn StdError) -> String {
    let mut out = e.to_string();
    let mut cur = e.source();
    while let Some(cause) = cur {
        if write!(out, ": {cause}").is_err() {
            break;
        }
        cur = cause.source();
    }
    out
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let problem = self.problem();
        let chain = self.cause_chain();
        let mut response = problem.to_response();
        response
            .extensions_mut()
            .insert(Arc::new(ErrorReport { problem, chain }));
        response
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
                Self::Unavailable {
                    code: "database.unavailable",
                    source: Box::new(e),
                }
            }
            other => Self::internal(other),
        }
    }
}

impl From<validator::ValidationErrors> for AppError {
    fn from(e: validator::ValidationErrors) -> Self {
        let mut fields: Vec<FieldError> = e
            .field_errors()
            .into_iter()
            .flat_map(|(field, errs)| {
                errs.iter().map(move |err| FieldError {
                    field: field.to_string(),
                    code: err.code.to_string(),
                    message: err.message.as_ref().map_or_else(
                        || format!("invalid value ({})", err.code),
                        ToString::to_string,
                    ),
                })
            })
            .collect();
        fields.sort_by(|a, b| a.field.cmp(&b.field).then_with(|| a.code.cmp(&b.code)));
        Self::Validation(fields)
    }
}
