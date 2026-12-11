use api::config::Config;
use api::state::AppState;
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use secrecy::SecretString;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

pub(crate) struct TestApp {
    router: Router,
}

pub(crate) struct Reply {
    pub(crate) status: StatusCode,
    pub(crate) headers: HeaderMap,
    pub(crate) json: Value,
}

impl Reply {
    pub(crate) fn session_cookie(&self) -> String {
        let raw = self
            .headers
            .get_all(header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .find(|v| v.starts_with("session=") && !v.starts_with("session=;"))
            .expect("response sets a session cookie");
        raw.split(';')
            .next()
            .expect("cookie has a name=value pair")
            .to_owned()
    }

    pub(crate) fn code(&self) -> &str {
        self.json["code"].as_str().expect("problem has a code")
    }
}

impl TestApp {
    pub(crate) fn new(db: PgPool) -> Self {
        let config = Config {
            database_url: SecretString::from("postgres://unused"),
            bind_addr: "127.0.0.1:0".parse().expect("valid addr"),
            allowed_origin: "http://localhost:5173".parse().expect("valid origin"),
            cookie_secure: false,
            session_ttl: time::Duration::hours(1),
            admin_email: "admin@example.com".to_owned(),
            admin_password: SecretString::from("an-unused-admin-password"),
        };
        Self {
            router: api::app::router(AppState::new(db, config)),
        }
    }

    pub(crate) async fn send(
        &self,
        method: Method,
        uri: &str,
        cookie: Option<&str>,
        body: Option<Value>,
    ) -> Reply {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(c) = cookie {
            builder = builder.header(header::COOKIE, c);
        }
        let request = match body {
            Some(json) => builder
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json.to_string())),
            None => builder.body(Body::empty()),
        }
        .expect("valid request");
        self.reply(request).await
    }

    pub(crate) async fn send_raw(&self, method: Method, uri: &str, raw_body: &str) -> Reply {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(raw_body.to_owned()))
            .expect("valid request");
        self.reply(request).await
    }

    async fn reply(&self, request: Request<Body>) -> Reply {
        let response = self
            .router
            .clone()
            .oneshot(request)
            .await
            .expect("router is infallible");
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body readable")
            .to_bytes();
        let json = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                panic!("non-JSON body ({e}): {}", String::from_utf8_lossy(&bytes))
            })
        };
        Reply {
            status,
            headers,
            json,
        }
    }

    pub(crate) async fn register(&self, email: &str) -> String {
        let reply = self
            .send(
                Method::POST,
                "/api/v1/auth/register",
                None,
                Some(serde_json::json!({"email": email, "password": "correct horse battery"})),
            )
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.json);
        reply.session_cookie()
    }
}
