use axum::http::{Method, StatusCode, header};
use sqlx::PgPool;

use crate::common::TestApp;

#[sqlx::test]
async fn unknown_route_is_a_problem_with_request_id(db: PgPool) {
    let app = TestApp::new(db);
    let reply = app.send(Method::GET, "/nope", None, None).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.code(), "route.not_found");
    assert_eq!(
        reply.headers[header::CONTENT_TYPE].to_str().unwrap(),
        "application/problem+json"
    );
    let request_id = reply.json["request_id"]
        .as_str()
        .expect("request_id present");
    assert_eq!(reply.headers["x-request-id"].to_str().unwrap(), request_id);
}

#[sqlx::test]
async fn wrong_method_is_a_problem(db: PgPool) {
    let app = TestApp::new(db);
    let reply = app.send(Method::DELETE, "/healthz", None, None).await;
    assert_eq!(reply.status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(reply.code(), "route.method_not_allowed");
}

#[sqlx::test]
async fn malformed_json_is_400_with_stable_code(db: PgPool) {
    let app = TestApp::new(db);
    let reply = app
        .send_raw(Method::POST, "/api/v1/auth/login", "{not json")
        .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.code(), "request.invalid_json");
}

#[sqlx::test]
async fn missing_field_is_400_naming_the_field(db: PgPool) {
    let app = TestApp::new(db);
    let reply = app
        .send_raw(Method::POST, "/api/v1/auth/login", r#"{"email":"a@b.co"}"#)
        .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.code(), "request.invalid_body");
    assert!(
        reply.json["detail"].as_str().unwrap().contains("password"),
        "{:?}",
        reply.json
    );
}

#[sqlx::test]
async fn oversized_body_is_413_problem(db: PgPool) {
    let app = TestApp::new(db);
    let big = format!(
        r#"{{"email":"a@b.co","password":"{}"}}"#,
        "x".repeat(70_000)
    );
    let reply = app.send_raw(Method::POST, "/api/v1/auth/login", &big).await;
    assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(reply.code(), "request.too_large");
}

#[sqlx::test]
async fn readiness_ok_then_503_without_leaking_details(db: PgPool) {
    let app = TestApp::new(db.clone());
    let ok = app.send(Method::GET, "/readyz", None, None).await;
    assert_eq!(ok.status, StatusCode::OK);

    db.close().await;
    let down = app.send(Method::GET, "/readyz", None, None).await;
    assert_eq!(down.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(down.code(), "database.unavailable");
    assert!(
        down.json.get("detail").is_none(),
        "5xx must not carry a detail: {:?}",
        down.json
    );
    assert!(down.json["request_id"].is_string());
}
