use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::common::TestApp;

async fn create(app: &TestApp, cookie: &str, title: &str) -> Value {
    let reply = app
        .send(
            Method::POST,
            "/api/v1/tasks",
            Some(cookie),
            Some(json!({"title": title})),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.json);
    reply.json
}

#[sqlx::test]
async fn tasks_require_authentication(db: PgPool) {
    let app = TestApp::new(db);
    let reply = app.send(Method::GET, "/api/v1/tasks", None, None).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn create_get_update_delete(db: PgPool) {
    let app = TestApp::new(db);
    let cookie = app.register("fay@example.com").await;
    let task = create(&app, &cookie, "  Write docs  ").await;
    assert_eq!(task["title"], "Write docs");
    assert_eq!(task["status"], "todo");
    assert_eq!(task["version"], 1);
    let url = format!("/api/v1/tasks/{}", task["id"].as_str().unwrap());

    let patched = app
        .send(
            Method::PATCH,
            &url,
            Some(&cookie),
            Some(json!({"version": 1, "status": "done"})),
        )
        .await;
    assert_eq!(patched.status, StatusCode::OK);
    assert_eq!(patched.json["status"], "done");
    assert_eq!(patched.json["version"], 2);
    assert_eq!(
        patched.json["title"], "Write docs",
        "untouched fields are preserved"
    );

    let gone = app.send(Method::DELETE, &url, Some(&cookie), None).await;
    assert_eq!(gone.status, StatusCode::NO_CONTENT);
    let missing = app.send(Method::GET, &url, Some(&cookie), None).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(missing.code(), "task.not_found");
}

#[sqlx::test]
async fn stale_version_is_409_and_does_not_apply(db: PgPool) {
    let app = TestApp::new(db);
    let cookie = app.register("gus@example.com").await;
    let task = create(&app, &cookie, "contested").await;
    let url = format!("/api/v1/tasks/{}", task["id"].as_str().unwrap());
    app.send(
        Method::PATCH,
        &url,
        Some(&cookie),
        Some(json!({"version": 1, "title": "first"})),
    )
    .await;
    let stale = app
        .send(
            Method::PATCH,
            &url,
            Some(&cookie),
            Some(json!({"version": 1, "title": "second"})),
        )
        .await;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    assert_eq!(stale.code(), "task.version_conflict");
    assert!(
        stale.json["detail"]
            .as_str()
            .unwrap()
            .contains("version is 2")
    );
    let now = app.send(Method::GET, &url, Some(&cookie), None).await;
    assert_eq!(now.json["title"], "first");
}

#[sqlx::test]
async fn other_users_tasks_look_nonexistent(db: PgPool) {
    let app = TestApp::new(db);
    let owner = app.register("hana@example.com").await;
    let intruder = app.register("ivan@example.com").await;
    let task = create(&app, &owner, "private").await;
    let url = format!("/api/v1/tasks/{}", task["id"].as_str().unwrap());

    for method in [Method::GET, Method::DELETE] {
        let reply = app.send(method, &url, Some(&intruder), None).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
    }
    let patch = app
        .send(
            Method::PATCH,
            &url,
            Some(&intruder),
            Some(json!({"version": 1, "title": "x"})),
        )
        .await;
    assert_eq!(patch.status, StatusCode::NOT_FOUND);
    let listed = app
        .send(Method::GET, "/api/v1/tasks", Some(&intruder), None)
        .await;
    assert_eq!(listed.json["items"].as_array().unwrap().len(), 0);
}

#[sqlx::test]
async fn validation_rejects_blank_title_and_bad_ids(db: PgPool) {
    let app = TestApp::new(db);
    let cookie = app.register("jo@example.com").await;
    let blank = app
        .send(
            Method::POST,
            "/api/v1/tasks",
            Some(&cookie),
            Some(json!({"title": "   "})),
        )
        .await;
    assert_eq!(blank.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(blank.json["errors"][0]["field"], "title");

    let bad_id = app
        .send(Method::GET, "/api/v1/tasks/not-a-uuid", Some(&cookie), None)
        .await;
    assert_eq!(bad_id.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_id.code(), "request.invalid_path");

    let bad_limit = app
        .send(Method::GET, "/api/v1/tasks?limit=0", Some(&cookie), None)
        .await;
    assert_eq!(bad_limit.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn keyset_pagination_walks_every_task_once_newest_first(db: PgPool) {
    let app = TestApp::new(db);
    let cookie = app.register("kim@example.com").await;
    for i in 0..5 {
        create(&app, &cookie, &format!("task {i}")).await;
    }
    let mut seen = Vec::new();
    let mut url = "/api/v1/tasks?limit=2".to_owned();
    loop {
        let page = app.send(Method::GET, &url, Some(&cookie), None).await;
        assert_eq!(page.status, StatusCode::OK);
        for item in page.json["items"].as_array().unwrap() {
            seen.push(item["title"].as_str().unwrap().to_owned());
        }
        match page.json["next_cursor"].as_str() {
            Some(cursor) => url = format!("/api/v1/tasks?limit=2&cursor={cursor}"),
            None => break,
        }
    }
    assert_eq!(seen, ["task 4", "task 3", "task 2", "task 1", "task 0"]);
}
