use axum::http::{Method, StatusCode, header};
use serde_json::json;
use sqlx::PgPool;

use crate::common::TestApp;

#[sqlx::test]
async fn register_sets_httponly_cookie_and_never_returns_hash(db: PgPool) {
    let app = TestApp::new(db);
    let reply = app
        .send(
            Method::POST,
            "/api/v1/auth/register",
            None,
            Some(json!({"email": "  Alice@Example.COM ", "password": "correct horse battery"})),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.json["email"], "alice@example.com");
    assert!(reply.json.get("password_hash").is_none());
    let cookie = reply.headers[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_lowercase();
    assert!(
        cookie.contains("httponly") && cookie.contains("samesite=lax"),
        "{cookie}"
    );
}

#[sqlx::test]
async fn weak_password_and_bad_email_report_every_field(db: PgPool) {
    let app = TestApp::new(db);
    let reply = app
        .send(
            Method::POST,
            "/api/v1/auth/register",
            None,
            Some(json!({"email": "not-an-email", "password": "short"})),
        )
        .await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.code(), "request.validation_failed");
    let fields: Vec<&str> = reply.json["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["field"].as_str().unwrap())
        .collect();
    assert_eq!(fields, ["email", "password"]);
}

#[sqlx::test]
async fn duplicate_email_is_409_case_insensitively(db: PgPool) {
    let app = TestApp::new(db);
    app.register("bob@example.com").await;
    let reply = app
        .send(
            Method::POST,
            "/api/v1/auth/register",
            None,
            Some(json!({"email": "BOB@example.com", "password": "correct horse battery"})),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(reply.code(), "auth.email_taken");
}

#[sqlx::test]
async fn wrong_password_and_unknown_email_are_indistinguishable(db: PgPool) {
    let app = TestApp::new(db);
    app.register("carol@example.com").await;
    let wrong = app
        .send(
            Method::POST,
            "/api/v1/auth/login",
            None,
            Some(json!({"email": "carol@example.com", "password": "definitely wrong"})),
        )
        .await;
    let unknown = app
        .send(
            Method::POST,
            "/api/v1/auth/login",
            None,
            Some(json!({"email": "nobody@example.com", "password": "definitely wrong"})),
        )
        .await;
    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unknown.status, StatusCode::UNAUTHORIZED);
    assert_eq!(wrong.code(), "auth.invalid_credentials");
    assert_eq!(wrong.json["detail"], unknown.json["detail"]);
}

#[sqlx::test]
async fn login_me_logout_roundtrip(db: PgPool) {
    let app = TestApp::new(db);
    app.register("dave@example.com").await;
    let login = app
        .send(
            Method::POST,
            "/api/v1/auth/login",
            None,
            Some(json!({"email": "dave@example.com", "password": "correct horse battery"})),
        )
        .await;
    assert_eq!(login.status, StatusCode::OK);
    let cookie = login.session_cookie();

    let me = app
        .send(Method::GET, "/api/v1/auth/me", Some(&cookie), None)
        .await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.json["email"], "dave@example.com");

    let out = app
        .send(Method::POST, "/api/v1/auth/logout", Some(&cookie), None)
        .await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);

    let again = app
        .send(Method::GET, "/api/v1/auth/me", Some(&cookie), None)
        .await;
    assert_eq!(again.status, StatusCode::UNAUTHORIZED);
    assert_eq!(again.code(), "auth.unauthenticated");
}

#[sqlx::test]
async fn missing_or_garbage_cookie_is_401(db: PgPool) {
    let app = TestApp::new(db);
    let none = app.send(Method::GET, "/api/v1/auth/me", None, None).await;
    assert_eq!(none.status, StatusCode::UNAUTHORIZED);
    let junk = app
        .send(
            Method::GET,
            "/api/v1/auth/me",
            Some("session=deadbeef"),
            None,
        )
        .await;
    assert_eq!(junk.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn expired_session_is_rejected(db: PgPool) {
    let app = TestApp::new(db.clone());
    let cookie = app.register("erin@example.com").await;
    sqlx::query("UPDATE sessions SET expires_at = now() - interval '1 second'")
        .execute(&db)
        .await
        .unwrap();
    let reply = app
        .send(Method::GET, "/api/v1/auth/me", Some(&cookie), None)
        .await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn first_admin_is_created_once_and_can_sign_in_with_the_admin_role(db: PgPool) {
    let created = api::features::auth::ensure_admin(
        &db,
        "root@example.com",
        "first-admin-password".to_owned(),
    )
    .await
    .unwrap();
    assert_eq!(created, api::features::auth::Bootstrapped::Created);

    let again =
        api::features::auth::ensure_admin(&db, "root@example.com", "another-password-1".to_owned())
            .await
            .unwrap();
    assert_eq!(again, api::features::auth::Bootstrapped::AlreadyPresent);

    let app = TestApp::new(db);
    let old = app
        .send(
            Method::POST,
            "/api/v1/auth/login",
            None,
            Some(json!({"email": "root@example.com", "password": "first-admin-password"})),
        )
        .await;
    assert_eq!(old.status, StatusCode::OK);
    assert_eq!(old.json["role"], "admin");

    let replaced = app
        .send(
            Method::POST,
            "/api/v1/auth/login",
            None,
            Some(json!({"email": "root@example.com", "password": "another-password-1"})),
        )
        .await;
    assert_eq!(replaced.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn registered_accounts_are_plain_users(db: PgPool) {
    let app = TestApp::new(db);
    let reply = app
        .send(
            Method::POST,
            "/api/v1/auth/register",
            None,
            Some(json!({"email": "bob@example.com", "password": "correct horse battery"})),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.json["role"], "user");
}

#[sqlx::test]
async fn admin_email_owned_by_a_plain_user_stops_startup_instead_of_being_ignored(db: PgPool) {
    let app = TestApp::new(db.clone());
    app.send(
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some(json!({"email": "carol@example.com", "password": "correct horse battery"})),
    )
    .await;

    let result = api::features::auth::ensure_admin(
        &db,
        "carol@example.com",
        "first-admin-password".to_owned(),
    )
    .await;
    let error = result.unwrap_err();
    assert!(
        matches!(
            error,
            api::features::auth::BootstrapError::EmailHasNoAdminRole { .. }
        ),
        "{error}"
    );
}
