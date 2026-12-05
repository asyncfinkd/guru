//! End-to-end HTTP tests against a real Postgres (one fresh database per test via `sqlx::test`).

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

fn app(pool: PgPool, allow_signup: bool) -> Router {
    app_with_cors(pool, allow_signup, Vec::new())
}

fn app_with_cors(pool: PgPool, allow_signup: bool, cors_origins: Vec<String>) -> Router {
    guru_http::router(guru_http::AppState {
        pool,
        config: guru_http::HttpConfig {
            allow_signup,
            cookie_secure: false,
            cors_origins,
        },
    })
}

struct Res {
    status: StatusCode,
    cookie: Option<String>,
    body: Value,
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
    if_match: Option<&str>,
) -> Res {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    if let Some(v) = if_match {
        req = req.header(header::IF_MATCH, v);
    }
    let req = match body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Res {
        status,
        cookie,
        body,
    }
}

async fn register(app: &Router, email: &str) -> String {
    let r = call(
        app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": email, "name": "Тест Тестов", "password": "очень-длинный-пароль"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    r.cookie.expect("session cookie")
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn health_and_gates(pool: PgPool) {
    let app = app(pool, true);
    assert_eq!(
        call(&app, "GET", "/healthz", None, None, None).await.status,
        StatusCode::OK
    );
    assert_eq!(
        call(&app, "GET", "/readyz", None, None, None).await.status,
        StatusCode::OK
    );
    let gates = call(&app, "GET", "/api/gates", None, None, None).await;
    assert_eq!(gates.status, StatusCode::OK);
    let slugs: Vec<_> = gates
        .body
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["slug"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(slugs[0], "starting-point");
    assert_eq!(gates.body[3]["display_number"], 3);
    assert_eq!(gates.body[3]["slug"], "implementation");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn unknown_api_route_is_json_404(pool: PgPool) {
    let r = call(&app(pool, true), "GET", "/api/nope", None, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(r.body["error"]["code"], "not_found");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn register_login_me_logout(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "Owner@Example.com").await;

    let me = call(&app, "GET", "/api/auth/me", Some(&cookie), None, None).await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["email"], "owner@example.com");

    let dup = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(
            json!({"email": "OWNER@example.com", "name": "X", "password": "очень-длинный-пароль"}),
        ),
        None,
    )
    .await;
    assert_eq!(dup.status, StatusCode::CONFLICT);
    assert_eq!(dup.body["error"]["code"], "email_taken");

    let bad = call(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({"email": "owner@example.com", "password": "wrong-password!"})),
        None,
    )
    .await;
    assert_eq!(bad.status, StatusCode::UNAUTHORIZED);
    assert_eq!(bad.body["error"]["code"], "invalid_credentials");

    let unknown = call(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({"email": "nobody@example.com", "password": "whatever-long"})),
        None,
    )
    .await;
    assert_eq!(unknown.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unknown.body["error"]["code"], "invalid_credentials");

    let ok = call(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({"email": "owner@example.com", "password": "очень-длинный-пароль"})),
        None,
    )
    .await;
    assert_eq!(ok.status, StatusCode::OK);
    let second = ok.cookie.unwrap();

    let out = call(&app, "POST", "/api/auth/logout", Some(&second), None, None).await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    assert_eq!(
        call(&app, "GET", "/api/auth/me", Some(&second), None, None)
            .await
            .status,
        StatusCode::UNAUTHORIZED
    );
    // The first session is unaffected.
    assert_eq!(
        call(&app, "GET", "/api/auth/me", Some(&cookie), None, None)
            .await
            .status,
        StatusCode::OK
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn register_validates_and_respects_signup_flag(pool: PgPool) {
    let open = app(pool.clone(), true);
    let short = call(
        &open,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "a@b.co", "name": "A", "password": "short"})),
        None,
    )
    .await;
    assert_eq!(short.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(short.body["error"]["details"]["field"], "password");

    let closed = app(pool, false);
    let r = call(
        &closed,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "a@b.co", "name": "A", "password": "очень-длинный-пароль"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert_eq!(r.body["error"]["code"], "signup_disabled");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn projects_require_auth(pool: PgPool) {
    let app = app(pool, true);
    let r = call(&app, "GET", "/api/projects", None, None, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let r = call(
        &app,
        "GET",
        "/api/projects",
        Some("guru_session=garbage"),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert_eq!(r.body["error"]["code"], "unauthenticated");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn project_crud_with_optimistic_concurrency(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;

    let created = call(
        &app,
        "POST",
        "/api/projects",
        Some(&cookie),
        Some(json!({"name": "  Коричное   яблоко "})),
        None,
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(created.body["name"], "Коричное яблоко");
    assert_eq!(created.body["version"], 1);
    let id = created.body["id"].as_str().unwrap().to_owned();

    let empty = call(
        &app,
        "POST",
        "/api/projects",
        Some(&cookie),
        Some(json!({"name": "   "})),
        None,
    )
    .await;
    assert_eq!(empty.status, StatusCode::UNPROCESSABLE_ENTITY);

    let list = call(&app, "GET", "/api/projects", Some(&cookie), None, None).await;
    assert_eq!(list.body.as_array().unwrap().len(), 1);

    let uri = format!("/api/projects/{id}");
    let no_precondition = call(
        &app,
        "PATCH",
        &uri,
        Some(&cookie),
        Some(json!({"name": "SIVRCE"})),
        None,
    )
    .await;
    assert_eq!(no_precondition.status, StatusCode::PRECONDITION_REQUIRED);

    let renamed = call(
        &app,
        "PATCH",
        &uri,
        Some(&cookie),
        Some(json!({"name": "SIVRCE"})),
        Some("\"1\""),
    )
    .await;
    assert_eq!(renamed.status, StatusCode::OK);
    assert_eq!(renamed.body["name"], "SIVRCE");
    assert_eq!(renamed.body["version"], 2);

    let stale = call(
        &app,
        "PATCH",
        &uri,
        Some(&cookie),
        Some(json!({"name": "Old tab"})),
        Some("1"),
    )
    .await;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    assert_eq!(stale.body["error"]["code"], "version_conflict");
    assert_eq!(stale.body["error"]["details"]["current"]["name"], "SIVRCE");

    let archived = call(
        &app,
        "PATCH",
        &uri,
        Some(&cookie),
        Some(json!({"lifecycle_status": "archived"})),
        Some("2"),
    )
    .await;
    assert_eq!(archived.status, StatusCode::OK);
    assert_eq!(
        call(&app, "GET", "/api/projects", Some(&cookie), None, None)
            .await
            .body
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        call(
            &app,
            "GET",
            "/api/projects?include_archived=true",
            Some(&cookie),
            None,
            None
        )
        .await
        .body
        .as_array()
        .unwrap()
        .len(),
        1
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn projects_are_isolated_between_organizations(pool: PgPool) {
    let app = app(pool, true);
    let alice = register(&app, "alice@example.com").await;
    let bob = register(&app, "bob@example.com").await;

    let p = call(
        &app,
        "POST",
        "/api/projects",
        Some(&alice),
        Some(json!({"name": "Alice project"})),
        None,
    )
    .await;
    let uri = format!("/api/projects/{}", p.body["id"].as_str().unwrap());

    assert_eq!(
        call(&app, "GET", "/api/projects", Some(&bob), None, None)
            .await
            .body
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        call(&app, "GET", &uri, Some(&bob), None, None).await.status,
        StatusCode::NOT_FOUND
    );
    let hijack = call(
        &app,
        "PATCH",
        &uri,
        Some(&bob),
        Some(json!({"name": "pwned"})),
        Some("1"),
    )
    .await;
    assert_eq!(hijack.status, StatusCode::NOT_FOUND);
    assert_eq!(
        call(&app, "GET", &uri, Some(&alice), None, None).await.body["name"],
        "Alice project"
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn oversized_body_is_rejected(pool: PgPool) {
    let app = app(pool, true);
    let big = "x".repeat(guru_http::BODY_LIMIT_BYTES + 1);
    let r = call(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({"email": big, "password": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::PAYLOAD_TOO_LARGE);
}

/// Web and API on different subdomains: credentialed CORS only for configured origins.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn cors_allows_only_configured_origin(pool: PgPool) {
    let app = app_with_cors(pool, false, vec!["https://guru.example.com".into()]);
    let preflight = |origin: &'static str| {
        Request::builder()
            .method("OPTIONS")
            .uri("/api/projects")
            .header(header::ORIGIN, origin)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "PATCH")
            .header(
                header::ACCESS_CONTROL_REQUEST_HEADERS,
                "content-type,if-match",
            )
            .body(Body::empty())
            .unwrap()
    };
    let res = app
        .clone()
        .oneshot(preflight("https://guru.example.com"))
        .await
        .unwrap();
    let h = res.headers();
    assert_eq!(
        h[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "https://guru.example.com"
    );
    assert_eq!(h[header::ACCESS_CONTROL_ALLOW_CREDENTIALS], "true");

    let res = app
        .clone()
        .oneshot(preflight("https://evil.example.com"))
        .await
        .unwrap();
    assert!(
        res.headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
}
