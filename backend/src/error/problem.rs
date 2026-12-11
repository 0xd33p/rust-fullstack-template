use axum::body::Body;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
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

impl Problem {
    pub(super) fn new(status: StatusCode, code: &str, title: &str, detail: Option<String>) -> Self {
        Self {
            type_uri: format!("urn:problem:{code}"),
            title: title.to_owned(),
            status: status.as_u16(),
            detail,
            code: code.to_owned(),
            request_id: None,
            errors: vec![],
        }
    }

    pub(super) fn with_errors(mut self, errors: Vec<FieldError>) -> Self {
        self.errors = errors;
        self
    }

    pub(super) fn from_status(status: StatusCode) -> Self {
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
        Self::new(status, code, title, None)
    }

    pub(super) fn to_response(&self) -> Response {
        let body = serde_json::to_vec(self).unwrap_or_else(|_| {
            br#"{"type":"urn:problem:internal","title":"Internal server error","status":500,"code":"internal"}"#.to_vec()
        });
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let mut response = Response::new(Body::from(body));
        *response.status_mut() = status;
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        response
    }
}
