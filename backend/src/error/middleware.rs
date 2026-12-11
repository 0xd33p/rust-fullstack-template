use std::sync::Arc;

use axum::extract::Request;
use axum::http::{Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use super::app_error::{AppError, ErrorReport};
use super::problem::Problem;

struct RequestContext {
    request_id: Option<String>,
    method: Method,
    path: String,
}

impl RequestContext {
    fn from_request(request: &Request) -> Self {
        Self {
            request_id: request
                .headers()
                .get("x-request-id")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned),
            method: request.method().clone(),
            path: request.uri().path().to_owned(),
        }
    }

    fn request_id(&self) -> &str {
        self.request_id.as_deref().unwrap_or("-")
    }
}

pub async fn error_context(request: Request, next: Next) -> Response {
    let context = RequestContext::from_request(&request);
    let response = next.run(request).await;
    let status = response.status();
    if !(status.is_client_error() || status.is_server_error()) {
        return response;
    }

    let (mut problem, chain) = recorded_problem(&response, status);
    problem.request_id.clone_from(&context.request_id);
    log_failure(&context, status, &problem, chain.as_deref());
    render(&problem, &response)
}

fn recorded_problem(response: &Response, status: StatusCode) -> (Problem, Option<String>) {
    match response.extensions().get::<Arc<ErrorReport>>() {
        Some(report) => (report.problem.clone(), report.chain.clone()),
        None => (Problem::from_status(status), None),
    }
}

fn log_failure(
    context: &RequestContext,
    status: StatusCode,
    problem: &Problem,
    chain: Option<&str>,
) {
    if status.is_server_error() {
        log_server_error(context, status, problem, chain);
    } else {
        log_client_rejection(context, status, problem);
    }
}

fn log_server_error(
    context: &RequestContext,
    status: StatusCode,
    problem: &Problem,
    chain: Option<&str>,
) {
    let (method, path, code) = (&context.method, &context.path, &problem.code);
    tracing::error!(
        %method, %path, status = status.as_u16(), %code,
        request_id = context.request_id(),
        error = chain.unwrap_or("server error without a recorded cause"),
        "request failed"
    );
}

fn log_client_rejection(context: &RequestContext, status: StatusCode, problem: &Problem) {
    let (method, path, code) = (&context.method, &context.path, &problem.code);
    tracing::info!(
        %method, %path, status = status.as_u16(), %code,
        request_id = context.request_id(),
        "request rejected"
    );
}

fn render(problem: &Problem, original: &Response) -> Response {
    let mut rendered = problem.to_response();
    for (name, value) in original.headers() {
        if name != header::CONTENT_TYPE && name != header::CONTENT_LENGTH {
            rendered.headers_mut().append(name.clone(), value.clone());
        }
    }
    rendered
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
