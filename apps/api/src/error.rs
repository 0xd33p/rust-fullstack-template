use std::error::Error as StdError;
use std::fmt::Write as _;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[doc = "One invalid field in a validation failure."]
pub struct FieldError {
    #[doc = "JSON field name."]
    pub field: String,
    #[doc = "Stable machine code, e.g. `length`, `email`."]
    pub code: String,
    #[doc = "Human-readable message."]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[doc = "RFC 9457 problem document sent to clients."]
pub struct Problem {
    #[serde(rename = "type")]
    #[doc = "URI reference identifying the problem type."]
    pub type_uri: String,
    #[doc = "Short summary, stable per `code`."]
    pub title: String,
    #[doc = "HTTP status."]
    pub status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[doc = "Explanation specific to this occurrence (absent for 5xx)."]
    pub detail: Option<String>,
    #[doc = "Stable machine-readable error code, e.g. `task.not_found`."]
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[doc = "Correlates the response with server logs."]
    pub request_id: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[doc = "Per-field problems for validation failures."]
    pub errors: Vec<FieldError>,
}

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

impl AppError {
    pub fn internal(e: impl StdError + Send + Sync + 'static) -> Self {
        Self::Internal(Box::new(e))
    }

    fn problem(&self) -> Problem {
        let (status, code, title, detail, errors): (StatusCode, &str, &str, Option<String>, _) =
            match self {
                Self::BadRequest { code, detail } => (
                    StatusCode::BAD_REQUEST,
                    code,
                    "Bad request",
                    Some(detail.clone()),
                    vec![],
                ),
                Self::TooLarge => (
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "request.too_large",
                    "Request body too large",
                    Some("The request body exceeds the 64 KiB limit.".to_owned()),
                    vec![],
                ),
                Self::Validation(errors) => (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "request.validation_failed",
                    "Validation failed",
                    Some("One or more fields are invalid.".to_owned()),
                    errors.clone(),
                ),
                Self::Unauthorized { code } => (
                    StatusCode::UNAUTHORIZED,
                    code,
                    "Authentication required",
                    Some("Missing, expired or invalid credentials.".to_owned()),
                    vec![],
                ),
                Self::NotFound { code } => (
                    StatusCode::NOT_FOUND,
                    code,
                    "Not found",
                    Some("The requested resource does not exist.".to_owned()),
                    vec![],
                ),
                Self::Conflict { code, detail } => (
                    StatusCode::CONFLICT,
                    code,
                    "Conflict",
                    Some(detail.clone()),
                    vec![],
                ),
                Self::Unavailable { code, .. } => (
                    StatusCode::SERVICE_UNAVAILABLE,
                    code,
                    "Service unavailable",
                    None,
                    vec![],
                ),
                Self::Internal(_) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Internal server error",
                    None,
                    vec![],
                ),
            };
        Problem {
            type_uri: format!("urn:problem:{code}"),
            title: title.to_owned(),
            status: status.as_u16(),
            detail,
            code: code.to_owned(),
            request_id: None,
            errors,
        }
    }
}

#[derive(Debug)]
struct ErrorReport {
    problem: Problem,
    chain: Option<String>,
}

fn render_chain(e: &dyn StdError) -> String {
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

fn problem_response(problem: &Problem) -> Response {
    let body = serde_json::to_vec(problem).unwrap_or_else(|_| {
        br#"{"type":"urn:problem:internal","title":"Internal server error","status":500,"code":"internal"}"#.to_vec()
    });
    let status = StatusCode::from_u16(problem.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let mut response = Response::new(Body::from(body));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );
    response
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let problem = self.problem();
        let chain = match &self {
            Self::Unavailable { .. } | Self::Internal(_) => Some(render_chain(&self)),
            _ => None,
        };
        let mut response = problem_response(&problem);
        response
            .extensions_mut()
            .insert(Arc::new(ErrorReport { problem, chain }));
        response
    }
}

pub async fn error_context(request: Request, next: Next) -> Response {
    let request_id = request
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let method = request.method().clone();
    let path = request.uri().path().to_owned();

    let response = next.run(request).await;
    let status = response.status();
    if !(status.is_client_error() || status.is_server_error()) {
        return response;
    }

    let report = response.extensions().get::<Arc<ErrorReport>>().cloned();
    let (mut problem, chain) = match report {
        Some(r) => (r.problem.clone(), r.chain.clone()),
        None => (synthesize(status), None),
    };
    problem.request_id.clone_from(&request_id);

    if status.is_server_error() {
        tracing::error!(
            %method, %path, status = status.as_u16(), code = %problem.code,
            request_id = request_id.as_deref().unwrap_or("-"),
            error = chain.as_deref().unwrap_or("server error without a recorded cause"),
            "request failed"
        );
    } else {
        tracing::info!(
            %method, %path, status = status.as_u16(), code = %problem.code,
            request_id = request_id.as_deref().unwrap_or("-"),
            "request rejected"
        );
    }

    let mut rendered = problem_response(&problem);
    for (name, value) in response.headers() {
        if name != header::CONTENT_TYPE && name != header::CONTENT_LENGTH {
            rendered.headers_mut().append(name.clone(), value.clone());
        }
    }
    rendered
}

fn synthesize(status: StatusCode) -> Problem {
    let (code, title) = match status {
        StatusCode::NOT_FOUND => ("route.not_found", "Route not found"),
        StatusCode::METHOD_NOT_ALLOWED => ("route.method_not_allowed", "Method not allowed"),
        StatusCode::REQUEST_TIMEOUT => ("request.timeout", "Request timed out"),
        StatusCode::PAYLOAD_TOO_LARGE => ("request.too_large", "Request body too large"),
        StatusCode::UNSUPPORTED_MEDIA_TYPE => {
            ("request.unsupported_media_type", "Unsupported media type")
        }
        s if s.is_server_error() => ("internal", "Internal server error"),
        _ => ("request.rejected", "Request rejected"),
    };
    Problem {
        type_uri: format!("urn:problem:{code}"),
        title: title.to_owned(),
        status: status.as_u16(),
        detail: None,
        code: code.to_owned(),
        request_id: None,
        errors: vec![],
    }
}

#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "signature is dictated by CatchPanicLayer::custom"
)]
pub fn panic_response(payload: Box<dyn std::any::Any + Send + 'static>) -> Response {
    let message = payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-string panic payload".to_owned());
    AppError::Internal(format!("handler panicked: {message}").into()).into_response()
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

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_CODES: &[&str] = &[
        "request.invalid_json",
        "request.invalid_body",
        "request.body_unreadable",
        "request.unsupported_media_type",
        "request.invalid_path",
        "request.invalid_query",
        "request.validation_failed",
        "request.too_large",
        "request.timeout",
        "request.rejected",
        "route.not_found",
        "route.method_not_allowed",
        "auth.email_taken",
        "auth.invalid_credentials",
        "auth.unauthenticated",
        "task.not_found",
        "task.version_conflict",
        "database.unavailable",
        "internal",
    ];

    fn io_error() -> std::io::Error {
        std::io::Error::other("secret internal detail")
    }

    #[test]
    fn every_variant_maps_to_the_documented_status_and_code() {
        let cases: Vec<(AppError, u16, &str)> = vec![
            (
                AppError::BadRequest {
                    code: "request.invalid_json",
                    detail: "x".into(),
                },
                400,
                "request.invalid_json",
            ),
            (AppError::TooLarge, 413, "request.too_large"),
            (
                AppError::Validation(vec![]),
                422,
                "request.validation_failed",
            ),
            (
                AppError::Unauthorized {
                    code: "auth.unauthenticated",
                },
                401,
                "auth.unauthenticated",
            ),
            (
                AppError::NotFound {
                    code: "task.not_found",
                },
                404,
                "task.not_found",
            ),
            (
                AppError::Conflict {
                    code: "task.version_conflict",
                    detail: "x".into(),
                },
                409,
                "task.version_conflict",
            ),
            (
                AppError::Unavailable {
                    code: "database.unavailable",
                    source: Box::new(io_error()),
                },
                503,
                "database.unavailable",
            ),
            (AppError::internal(io_error()), 500, "internal"),
        ];
        for (error, status, code) in cases {
            let problem = error.problem();
            assert_eq!(problem.status, status, "status for {code}");
            assert_eq!(problem.code, code);
            assert!(ALL_CODES.contains(&code), "{code} missing from ALL_CODES");
        }
    }

    #[test]
    fn server_errors_never_leak_internals_to_the_client() {
        for error in [
            AppError::internal(io_error()),
            AppError::Unavailable {
                code: "database.unavailable",
                source: Box::new(io_error()),
            },
        ] {
            let body = serde_json::to_string(&error.problem()).expect("serialisable");
            assert!(!body.contains("secret internal detail"), "{body}");
            assert!(error.problem().detail.is_none());
        }
    }

    #[test]
    fn cause_chain_is_rendered_for_the_log() {
        let error = AppError::internal(io_error());
        let chain = render_chain(&error);
        assert!(chain.contains("secret internal detail"), "{chain}");
    }

    #[test]
    fn errors_md_documents_every_code() {
        let doc = include_str!("../../../docs/ERRORS.md");
        for code in ALL_CODES {
            assert!(
                doc.contains(&format!("`{code}`")),
                "docs/ERRORS.md does not document `{code}`"
            );
        }
    }
}
