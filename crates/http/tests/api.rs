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
        integrations: Default::default(),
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
    // Every method the routes use, or the browser blocks it cross-origin (saves are PUT).
    let methods = h[header::ACCESS_CONTROL_ALLOW_METHODS].to_str().unwrap();
    for m in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
        assert!(
            methods.split(',').any(|x| x.trim() == m),
            "{m} missing from {methods}"
        );
    }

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

async fn new_project(app: &Router, cookie: &str) -> String {
    let r = call(
        app,
        "POST",
        "/api/projects",
        Some(cookie),
        Some(json!({"name": "Кофейня"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED);
    r.body["id"].as_str().unwrap().to_owned()
}

/// docs/domain/01-gates-0-2.md «Passport and catalog rules»: passport.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_save_with_versions(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let uri = format!("/api/projects/{project}/profile");

    let empty = call(&app, "GET", &uri, Some(&cookie), None, None).await;
    assert_eq!(empty.status, StatusCode::OK);
    assert_eq!(empty.body["version"], 0);
    assert_eq!(empty.body["timezone"], "Europe/Moscow");

    let body = json!({"niche": " кофейни ", "website": "кофе.рф", "geography": "Москва", "timezone": "Asia/Tbilisi"});
    let r = call(&app, "PUT", &uri, Some(&cookie), Some(body.clone()), None).await;
    assert_eq!(r.status, StatusCode::PRECONDITION_REQUIRED);
    let r = call(
        &app,
        "PUT",
        &uri,
        Some(&cookie),
        Some(body.clone()),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["version"], 1);
    assert_eq!(r.body["niche"], "кофейни");
    assert_eq!(r.body["website"], "https://кофе.рф");
    assert_eq!(r.body["geography"], "Москва");
    assert_eq!(r.body["timezone"], "Asia/Tbilisi");

    // A second «first save» conflicts and returns the current passport.
    let r = call(
        &app,
        "PUT",
        &uri,
        Some(&cookie),
        Some(body.clone()),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 1);

    let r = call(
        &app,
        "PUT",
        &uri,
        Some(&cookie),
        Some(json!({"niche": "кафе"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["version"], 2);
    assert_eq!(
        r.body["website"],
        Value::Null,
        "PUT replaces the whole passport"
    );
    assert_eq!(r.body["timezone"], "Europe/Moscow");

    for (field, value) in [
        ("website", json!("ftp://x.ru")),
        ("niche", json!("я".repeat(201))),
        ("timezone", json!("Moscow")),
    ] {
        let r = call(
            &app,
            "PUT",
            &uri,
            Some(&cookie),
            Some(json!({ field: value })),
            Some("2"),
        )
        .await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{field}");
        assert_eq!(r.body["error"]["details"]["field"], field);
    }

    let stranger = register(&app, "stranger@example.com").await;
    assert_eq!(
        call(&app, "GET", &uri, Some(&stranger), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let r = call(
        &app,
        "PUT",
        &uri,
        Some(&stranger),
        Some(json!({})),
        Some("2"),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Passport and catalog rules»: catalog.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn catalog_categories_and_products(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}");
    let c = Some(cookie.as_str());

    let coffee = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": " Кофе  в зёрнах "})),
        None,
    )
    .await;
    assert_eq!(coffee.status, StatusCode::CREATED);
    assert_eq!(coffee.body["name"], "Кофе в зёрнах");
    let coffee_id = coffee.body["id"].as_str().unwrap().to_owned();
    let tea = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": "Чай"})),
        None,
    )
    .await;
    let tea_id = tea.body["id"].as_str().unwrap().to_owned();
    let dup = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": "кофе в ЗЁРНАХ"})),
        None,
    )
    .await;
    assert_eq!(dup.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(dup.body["error"]["details"]["field"], "name");

    let product = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(
            json!({"name": "Эфиопия", "continuum": "pure_product", "description": " Зерно ", "primary_category_id": coffee_id,
                    "additional_category_ids": [tea_id, coffee_id, tea_id]}),
        ),
        None,
    )
    .await;
    assert_eq!(product.status, StatusCode::CREATED, "{:?}", product.body);
    assert_eq!(product.body["continuum"], "pure_product");
    assert_eq!(product.body["description"], "Зерно");
    assert_eq!(product.body["primary_category_id"], coffee_id.as_str());
    assert_eq!(product.body["additional_category_ids"], json!([tea_id]));
    let product_id = product.body["id"].as_str().unwrap().to_owned();

    // Categories from another project are refused.
    let other = new_project(&app, &cookie).await;
    let foreign = call(
        &app,
        "POST",
        &format!("/api/projects/{other}/categories"),
        c,
        Some(json!({"name": "Чужая"})),
        None,
    )
    .await;
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(json!({"name": "Кения", "primary_category_id": foreign.body["id"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Update with If-Match; stale version conflicts.
    let uri = format!("{base}/products/{product_id}");
    let r = call(
        &app,
        "PATCH",
        &uri,
        c,
        Some(json!({"name": "Эфиопия Сидамо", "primary_category_id": tea_id})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["version"], 2);
    assert_eq!(
        r.body["continuum"],
        Value::Null,
        "PATCH replaces the product"
    );
    assert_eq!(r.body["additional_category_ids"], json!([]));
    let r = call(
        &app,
        "PATCH",
        &uri,
        c,
        Some(json!({"name": "x"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(
        r.body["error"]["details"]["current"]["name"],
        "Эфиопия Сидамо"
    );

    // Renaming a category; deleting the primary category leaves the product without one.
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/categories/{tea_id}"),
        c,
        Some(json!({"name": "Чай и травы"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = call(
        &app,
        "DELETE",
        &format!("{base}/categories/{tea_id}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let catalog = call(&app, "GET", &format!("{base}/catalog"), c, None, None).await;
    assert_eq!(catalog.body["categories"].as_array().unwrap().len(), 1);
    assert_eq!(
        catalog.body["products"][0]["primary_category_id"],
        Value::Null
    );

    // Outsiders see nothing.
    let stranger = register(&app, "stranger@example.com").await;
    let s = Some(stranger.as_str());
    assert_eq!(
        call(&app, "GET", &format!("{base}/catalog"), s, None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "DELETE", &uri, s, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        s,
        Some(json!({"name": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    assert_eq!(
        call(&app, "DELETE", &uri, c, None, None).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(&app, "DELETE", &uri, c, None, None).await.status,
        StatusCode::NOT_FOUND
    );
}

/// docs/domain/01-gates-0-2.md «Block statuses and gate progress».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn starting_point_status_follows_basic_facts(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let status_uri = format!("/api/projects/{project}/starting-point/status");

    let r = call(&app, "GET", &status_uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["blocks"][0]["key"], "basic-info");
    assert_eq!(
        r.body["blocks"][0]["status"], "in_progress",
        "the project name is filled"
    );
    assert_eq!(r.body["blocks"].as_array().unwrap().len(), 10);
    assert_eq!(r.body["progress"], 6);

    let body = json!({"niche": "кофейни", "website": "кофе.рф", "geography": "Москва"});
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        c,
        Some(body),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let product = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Эфиопия"})),
        None,
    )
    .await;
    let r = call(&app, "GET", &status_uri, c, None, None).await;
    assert_eq!(r.body["blocks"][0]["status"], "ready");
    // The website is also the home page of «Платформа», so the marketing system block is in progress.
    assert_eq!(r.body["blocks"][8]["status"], "in_progress");
    assert_eq!(r.body["progress"], 17);
    assert_eq!(r.body["products"][0]["product_id"], product.body["id"]);
    assert_eq!(r.body["products"][0]["status"], "not_started");

    let stranger = register(&app, "stranger@example.com").await;
    let r = call(&app, "GET", &status_uri, Some(&stranger), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/00-gates-overview.md «Gate progress in the sidebar», «Sidebar block lists».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn sidebar_gate_lists(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/sidebar");

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let gates = r.body.as_array().unwrap();
    let slugs: Vec<&str> = gates.iter().map(|g| g["slug"].as_str().unwrap()).collect();
    assert_eq!(
        slugs,
        [
            "starting-point",
            "analytics",
            "traffic-readiness",
            "implementation",
            "evaluation",
            "forecasting",
            "reports"
        ]
    );
    // Gate 0: 9 counted blocks, the project name fills «Базовые сведения»; 7 company steps listed.
    assert_eq!(gates[0]["blocks"], 9);
    assert_eq!(gates[0]["progress"], 6);
    assert_eq!(gates[0]["steps"].as_array().unwrap().len(), 7);
    assert_eq!(gates[0]["steps"][0]["key"], "basic-info");
    assert_eq!(gates[0]["steps"][0]["status"], "in_progress");
    // Gate 1 without a product: demand, audience and the 18 site-audit cards; 15 listed.
    assert_eq!(gates[1]["blocks"], 20);
    assert_eq!(gates[1]["steps"].as_array().unwrap().len(), 15);
    assert_eq!(gates[2]["blocks"], 14);
    assert_eq!(gates[2]["steps"][0]["key"], "company-domain");
    // Gate 3: the company message, the 11 5A tools and «Блог · Компания», in live order.
    assert_eq!(gates[3]["blocks"], 13);
    let g3 = gates[3]["steps"].as_array().unwrap();
    assert_eq!(g3.len(), 13);
    assert_eq!(g3[0]["key"], "message");
    assert_eq!(g3[1]["key"], "tool:pr_publications");
    assert_eq!(g3[7]["key"], "blog");
    assert_eq!(gates[4]["blocks"], 6);
    assert_eq!(gates[5]["blocks"], 0);
    assert_eq!(gates[5]["steps"].as_array().unwrap().len(), 6);
    assert_eq!(gates[6]["blocks"], 0);

    // With a selected product its units are counted (Gate 1 +4, Gate 2 +6, the 5A stages at 50%).
    let product = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Эфиопия"})),
        None,
    )
    .await;
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/product-selection"),
        c,
        Some(json!({"category_id": null, "uncategorized": true, "product_id": product.body["id"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &uri, c, None, None).await;
    let gates = r.body.as_array().unwrap();
    assert_eq!(gates[0]["blocks"], 9);
    assert_eq!(gates[1]["blocks"], 24);
    assert_eq!(gates[1]["steps"].as_array().unwrap().len(), 15);
    assert_eq!(gates[2]["blocks"], 20);
    // Gate 3 counts the product message and its 5 campaigns; the list stays the company units.
    assert_eq!(gates[3]["blocks"], 19);
    assert_eq!(gates[3]["steps"].as_array().unwrap().len(), 13);
    assert_eq!(gates[5]["blocks"], 5);
    assert_eq!(gates[5]["progress"], 50);

    let stranger = register(&app, "stranger@example.com").await;
    let r = call(&app, "GET", &uri, Some(&stranger), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn gate_product_readiness_uses_each_products_own_units(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}");
    let c = Some(cookie.as_str());
    let add = |name, continuum| {
        let (app, uri) = (&app, format!("{base}/products"));
        async move {
            let r = call(
                app,
                "POST",
                &uri,
                c,
                Some(json!({ "name": name, "continuum": continuum })),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
            r.body["id"].as_str().unwrap().to_owned()
        }
    };
    let product = add("Product", "pure_product").await;
    let service = add("Service", "pure_service").await;
    let get = |gate| {
        let (app, uri) = (&app, format!("{base}/gates/{gate}/product-readiness"));
        async move {
            let r = call(app, "GET", &uri, c, None, None).await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
            let rows = r.body.as_array().unwrap().clone();
            assert_eq!(rows.len(), 2);
            rows
        }
    };
    let status = |rows: &[Value], id: &str| {
        rows.iter().find(|row| row["product_id"] == id).unwrap()["status"].clone()
    };
    let before = get("analytics").await;
    assert_eq!(status(&before, &product), "not_started");
    assert_eq!(status(&before, &service), "not_started");

    let added = call(
        &app,
        "POST",
        &format!("{base}/site-audit/product-pages/{product}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(added.status, StatusCode::OK, "{:?}", added.body);
    let after = get("analytics").await;
    assert_eq!(status(&after, &product), "in_progress");
    assert_eq!(status(&after, &service), "not_started");

    let _ = get("traffic-readiness").await;
    let before = get("implementation").await;
    assert_eq!(status(&before, &service), "not_started");
    let message = format!("{base}/products/{service}/implementation/message");
    for (op, payload) in [
        (
            "variant",
            json!({ "stage": "consider", "variant": 0, "text": "Test message" }),
        ),
        ("choice", json!({ "stage": "consider", "variant": 0 })),
    ] {
        let saved = call(
            &app,
            "PUT",
            &format!("{message}/{op}"),
            c,
            Some(payload),
            None,
        )
        .await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    }
    let after = get("implementation").await;
    assert_eq!(status(&after, &service), "in_progress");
    assert_eq!(status(&after, &product), status(&before, &product));

    let stranger = register(&app, "stranger@example.com").await;
    let uri = format!("{base}/gates/analytics/product-readiness");
    let hidden = call(&app, "GET", &uri, Some(&stranger), None, None).await;
    assert_eq!(hidden.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Цель проекта и ограничения».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn project_goals_lifecycle(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/goals");
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let goal_status = |body: &Value| body["blocks"][1]["status"].clone();

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body, json!({"active": [], "archived": []}));
    assert_eq!(
        goal_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "not_started"
    );

    // First goal is primary and created with a field.
    let first = call(
        &app,
        "POST",
        &base,
        c,
        Some(json!({"metric": "leads"})),
        None,
    )
    .await;
    assert_eq!(first.status, StatusCode::CREATED, "{:?}", first.body);
    assert_eq!(first.body["is_primary"], true);
    let first_id = first.body["id"].as_str().unwrap().to_owned();
    assert_eq!(
        goal_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );

    let full = json!({"description": "155 заявок", "metric": "leads", "target_value": "155", "deadline": "2027-03-31",
        "budget": "300000", "allowed_cost": "1935.5"});
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{first_id}"),
        c,
        Some(full.clone()),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::PRECONDITION_REQUIRED);
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{first_id}"),
        c,
        Some(full.clone()),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["allowed_cost"], "1935.50");
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{first_id}"),
        c,
        Some(full.clone()),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{first_id}"),
        c,
        Some(json!({"budget": "-1"})),
        Some("2"),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"]["details"]["field"], "budget");
    let s = call(&app, "GET", &status_uri, c, None, None).await;
    assert_eq!(goal_status(&s.body), "ready");
    assert_eq!(
        s.body["progress"], 17,
        "basic-info in progress (0.5) + goal ready (1) of 9"
    );

    // Up to 3 active goals; additional ones are not primary.
    let second = call(&app, "POST", &base, c, Some(json!({})), None).await;
    assert_eq!(second.body["is_primary"], false);
    let second_id = second.body["id"].as_str().unwrap().to_owned();
    call(&app, "POST", &base, c, Some(json!({})), None).await;
    let r = call(&app, "POST", &base, c, Some(json!({})), None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"]["details"]["field"], "goals");

    // Make the second primary: status follows the primary goal.
    let r = call(
        &app,
        "POST",
        &format!("{base}/{second_id}/primary"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let list = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(list.body["active"][0]["id"], second_id.as_str());
    assert_eq!(
        goal_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );

    // Archiving the primary hands primary to the oldest active goal (the first one).
    let r = call(
        &app,
        "POST",
        &format!("{base}/{second_id}/archive"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let list = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(list.body["active"][0]["id"], first_id.as_str());
    assert_eq!(list.body["active"][0]["is_primary"], true);
    assert_eq!(list.body["archived"][0]["id"], second_id.as_str());
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{second_id}"),
        c,
        Some(json!({})),
        Some("9"),
    )
    .await;
    assert_eq!(
        r.status,
        StatusCode::NOT_FOUND,
        "archived goals are read-only"
    );

    // Restore works below the limit and does not steal primary.
    let r = call(
        &app,
        "POST",
        &format!("{base}/{second_id}/restore"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["is_primary"], false);
    call(
        &app,
        "POST",
        &format!("{base}/{second_id}/archive"),
        c,
        None,
        None,
    )
    .await;
    call(&app, "POST", &base, c, Some(json!({})), None).await;
    let r = call(
        &app,
        "POST",
        &format!("{base}/{second_id}/restore"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Economics.
    let eco = format!("/api/projects/{project}/economics");
    let r = call(&app, "GET", &eco, c, None, None).await;
    assert_eq!(r.body["version"], 0);
    let r = call(
        &app,
        "PUT",
        &eco,
        c,
        Some(json!({"average_check": "1500.5", "target_cpa": "900"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["average_check"], "1500.50");
    let r = call(
        &app,
        "PUT",
        &eco,
        c,
        Some(json!({"average_check": "-1"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "average_check");
    let r = call(&app, "PUT", &eco, c, Some(json!({})), Some("0")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);

    let stranger = register(&app, "stranger@example.com").await;
    for (method, uri) in [
        ("GET", base.clone()),
        ("POST", base.clone()),
        ("POST", format!("{base}/{first_id}/archive")),
        ("GET", eco.clone()),
    ] {
        let body = (method == "POST" && uri == base).then(|| json!({}));
        let r = call(&app, method, &uri, Some(&stranger), body, None).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{method} {uri}");
    }
}

/// docs/domain/01-gates-0-2.md «Цель бренда».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn brand_purpose_save_and_status(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/brand-purpose");
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let brand_status = |body: &Value| body["blocks"][2]["status"].clone();

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["version"], 0);
    assert_eq!(
        brand_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "not_started"
    );

    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"functional": " польза "})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::PRECONDITION_REQUIRED);
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"functional": " польза "})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["functional"], "польза");
    assert_eq!(
        brand_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );

    let all = json!({"functional": "польза", "higher": "смысл", "unified": "цель"});
    let r = call(&app, "PUT", &uri, c, Some(all.clone()), Some("1")).await;
    assert_eq!(r.body["version"], 2);
    assert_eq!(
        brand_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "ready"
    );
    let r = call(&app, "PUT", &uri, c, Some(all), Some("1")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 2);
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"higher": "я".repeat(2001)})),
        Some("2"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "higher");

    let stranger = register(&app, "stranger@example.com").await;
    assert_eq!(
        call(&app, "GET", &uri, Some(&stranger), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let r = call(
        &app,
        "PUT",
        &uri,
        Some(&stranger),
        Some(json!({})),
        Some("2"),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Сегментация · Компания».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_segments_lifecycle(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/segments");
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let seg_status = |body: &Value| body["blocks"][3]["status"].clone();

    assert_eq!(
        call(&app, "GET", &base, c, None, None).await.body,
        json!({"active": [], "archived": []})
    );
    let first = call(&app, "POST", &base, c, Some(json!({})), None).await;
    assert_eq!(first.status, StatusCode::CREATED);
    assert_eq!(first.body["is_primary"], true);
    let first_id = first.body["id"].as_str().unwrap().to_owned();
    assert_eq!(
        seg_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "not_started"
    );

    let full = json!({"name": "  Частные   покупатели ", "geography": "Москва", "demographics": "25–40",
        "psychographics": "ценит время", "behavior": "онлайн", "need_response": "скорость", "unified": "Горожане"});
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{first_id}"),
        c,
        Some(full.clone()),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["name"], "Частные покупатели");
    assert_eq!(
        seg_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "ready"
    );
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{first_id}"),
        c,
        Some(full.clone()),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);

    // Names are unique among active segments, ignoring case.
    let second = call(
        &app,
        "POST",
        &base,
        c,
        Some(json!({"name": "частные ПОКУПАТЕЛИ"})),
        None,
    )
    .await;
    assert_eq!(second.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(second.body["error"]["details"]["field"], "name");
    let second = call(
        &app,
        "POST",
        &base,
        c,
        Some(json!({"name": "Корпоративные"})),
        None,
    )
    .await;
    assert_eq!(second.body["is_primary"], false);
    let second_id = second.body["id"].as_str().unwrap().to_owned();
    assert_eq!(
        seg_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{second_id}"),
        c,
        Some(json!({"name": "Частные покупатели"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "name");

    // Up to 5 active.
    for i in 0..3 {
        let r = call(
            &app,
            "POST",
            &base,
            c,
            Some(json!({"name": format!("S{i}")})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::CREATED);
    }
    let r = call(&app, "POST", &base, c, Some(json!({})), None).await;
    assert_eq!(r.body["error"]["details"]["field"], "segments");

    // Primary switch, then archive the primary: the oldest active one takes over.
    assert_eq!(
        call(
            &app,
            "POST",
            &format!("{base}/{second_id}/primary"),
            c,
            None,
            None
        )
        .await
        .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(
            &app,
            "POST",
            &format!("{base}/{second_id}/archive"),
            c,
            None,
            None
        )
        .await
        .status,
        StatusCode::NO_CONTENT
    );
    let list = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(list.body["active"][0]["id"], first_id.as_str());
    assert_eq!(list.body["active"][0]["is_primary"], true);
    assert_eq!(list.body["archived"][0]["id"], second_id.as_str());

    // Restoring with a taken name is refused; with a free name it works and is not primary.
    let taken = call(
        &app,
        "POST",
        &base,
        c,
        Some(json!({"name": "корпоративные"})),
        None,
    )
    .await;
    let r = call(
        &app,
        "POST",
        &format!("{base}/{second_id}/restore"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(
        r.body["error"]["details"]["field"], "segments",
        "5 active again"
    );
    let taken_id = taken.body["id"].as_str().unwrap();
    call(
        &app,
        "POST",
        &format!("{base}/{taken_id}/archive"),
        c,
        None,
        None,
    )
    .await;
    let r = call(
        &app,
        "POST",
        &format!("{base}/{second_id}/restore"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["is_primary"], false);
    let r = call(
        &app,
        "POST",
        &format!("{base}/{taken_id}/restore"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "segments");
    call(
        &app,
        "POST",
        &format!("{base}/{second_id}/archive"),
        c,
        None,
        None,
    )
    .await;
    let r = call(
        &app,
        "POST",
        &format!("{base}/{taken_id}/restore"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = call(
        &app,
        "POST",
        &format!("{base}/{taken_id}/archive"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(
        &app,
        "POST",
        &format!("{base}/{second_id}/restore"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = call(
        &app,
        "POST",
        &format!("{base}/{taken_id}/restore"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "segments");

    let stranger = register(&app, "stranger@example.com").await;
    assert_eq!(
        call(&app, "GET", &base, Some(&stranger), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let r = call(
        &app,
        "POST",
        &format!("{base}/{first_id}/archive"),
        Some(&stranger),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Позиционирование · Компания».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn positioning_save_and_status(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/positioning");
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let block = |body: &Value| body["blocks"][4]["status"].clone();

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["version"], 0);
    let s = call(&app, "GET", &status_uri, c, None, None).await.body;
    assert_eq!(s["blocks"][4]["key"], "positioning");
    assert_eq!(block(&s), "not_started");

    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"basis": " ручная работа "})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["basis"], "ручная работа");
    assert_eq!(
        block(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );

    let all = json!({"category": "одежда", "key_difference": "винтаж", "basis": "вручную", "unified": "позиция"});
    let r = call(&app, "PUT", &uri, c, Some(all.clone()), Some("1")).await;
    assert_eq!(r.body["version"], 2);
    assert_eq!(
        block(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "ready"
    );
    let r = call(&app, "PUT", &uri, c, Some(all), Some("1")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 2);
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"key_difference": "я".repeat(2001)})),
        Some("2"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "key_difference");

    let stranger = register(&app, "stranger@example.com").await;
    let r = call(&app, "GET", &uri, Some(&stranger), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// Swagger UI was removed: the OpenAPI document exists only as `guru-api openapi` output for `pnpm gen`.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn api_docs_are_not_served(pool: PgPool) {
    let app = app(pool, false);
    for path in ["/docs/", "/openapi.json"] {
        let r = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::NOT_FOUND, "{path}");
    }
    let doc: serde_json::Value = serde_json::from_str(&guru_http::openapi_json()).unwrap();
    assert_eq!(doc["info"]["title"], "GURU API");
    assert!(doc["paths"]["/api/projects"].is_object());
}

/// docs/domain/01-gates-0-2.md «УТП · Компания».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_usp_lifecycle(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/usp");
    let archive = format!("/api/projects/{project}/usp/archive");
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let status = |body: &Value| {
        assert_eq!(body["blocks"][5]["key"], "usp");
        assert_eq!(body["blocks"][5]["counted"], false);
        body["blocks"][5]["status"].clone()
    };

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["current"]["version"], 0);
    assert_eq!(r.body["history"], json!([]));
    let s = call(&app, "GET", &status_uri, c, None, None).await.body;
    assert_eq!(status(&s), "not_required");
    let progress_before = s["progress"].clone();

    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"strength": " подарок "})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["strength"], "подарок");
    let s = call(&app, "GET", &status_uri, c, None, None).await.body;
    assert_eq!(status(&s), "in_progress");
    assert_eq!(s["progress"], progress_before, "УТП is not counted");

    // A second create races with the existing one.
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"unified": "x"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 1);

    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"strength": "подарок", "unified": "Вещь в одном экземпляре"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.body["version"], 2);
    assert_eq!(
        status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "ready"
    );
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"uniqueness": "я".repeat(2001)})),
        Some("2"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "uniqueness");

    // «Удалить УТП».
    assert_eq!(
        call(&app, "POST", &archive, c, None, None).await.status,
        StatusCode::PRECONDITION_REQUIRED
    );
    let r = call(&app, "POST", &archive, c, None, Some("1")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(
        call(&app, "POST", &archive, c, None, Some("2"))
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["current"]["version"], 0);
    assert_eq!(r.body["history"][0]["unified"], "Вещь в одном экземпляре");
    assert_eq!(
        status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "not_required"
    );
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"unified": "новое"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.body["version"], 1);

    let stranger = register(&app, "stranger@example.com").await;
    assert_eq!(
        call(&app, "GET", &uri, Some(&stranger), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "POST", &archive, Some(&stranger), None, Some("1"))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

/// docs/domain/01-gates-0-2.md «Оффер и CTA · Компания».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_offers_lifecycle(pool: PgPool) {
    let db = pool.clone();
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/offers");
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let status = |body: &Value| {
        assert_eq!(body["blocks"][6]["key"], "offer");
        body["blocks"][6]["status"].clone()
    };

    let seg = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/segments"),
        c,
        Some(json!({})),
        None,
    )
    .await;
    let seg_id = seg.body["id"].as_str().unwrap().to_string();

    assert_eq!(
        call(&app, "GET", &base, c, None, None).await.body,
        json!([])
    );
    let r = call(&app, "POST", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let id = r.body["id"].as_str().unwrap().to_string();
    let uri = format!("{base}/{id}");
    assert_eq!(
        status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "not_started"
    );

    let full = json!({"segment_id": seg_id, "rational": "доставка", "irrational": "уверенность", "social": "отзывы",
        "unified": " Гарантия — или вернём деньги ", "cta_primary": "Купить"});
    assert_eq!(
        call(&app, "PATCH", &uri, c, Some(full.clone()), None)
            .await
            .status,
        StatusCode::PRECONDITION_REQUIRED
    );
    let r = call(&app, "PATCH", &uri, c, Some(full.clone()), Some("1")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["unified"], "Гарантия — или вернём деньги");
    assert_eq!(r.body["version"], 2);
    assert_eq!(
        status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "ready"
    );
    let r = call(&app, "PATCH", &uri, c, Some(full.clone()), Some("1")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 2);

    // Same wording again: no new version. A changed CTA within 10 minutes folds into its Gate 0
    // version; an older version stays and a new one is appended.
    let mut changed = full.clone();
    changed["cta_primary"] = json!("Заказать");
    call(&app, "PATCH", &uri, c, Some(full.clone()), Some("2")).await;
    call(&app, "PATCH", &uri, c, Some(changed.clone()), Some("3")).await;
    let versions = || async {
        sqlx::query_as::<_, (String, Option<String>, Option<String>)>(
            "select field, value, rational from company_offer_versions order by approved_at, id",
        )
        .fetch_all(&db)
        .await
        .unwrap()
    };
    let v = versions().await;
    let fields: Vec<&str> = v.iter().map(|v| v.0.as_str()).collect();
    assert_eq!(fields, ["unified", "cta_primary"]);
    assert_eq!(v[0].2.as_deref(), Some("доставка"));
    assert_eq!(v[1].1.as_deref(), Some("Заказать"));
    sqlx::query(
        "update company_offer_versions set approved_at = approved_at - interval '11 minutes'",
    )
    .execute(&db)
    .await
    .unwrap();
    call(&app, "PATCH", &uri, c, Some(full.clone()), Some("4")).await;
    let v = versions().await;
    assert_eq!(v.len(), 3);
    assert_eq!(v[2].1.as_deref(), Some("Купить"));

    // A second, empty offer makes the block in progress again.
    let second = call(&app, "POST", &base, c, None, None).await.body["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{second}"),
        c,
        Some(json!({"segment_id": "01900000-0000-7000-8000-000000000000"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "segment_id");
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/{second}"),
        c,
        Some(json!({"cta_secondary": "я".repeat(201)})),
        Some("1"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "cta_secondary");

    // Deleting the segment keeps the link but the offer is no longer ready.
    let r = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/segments/{seg_id}/archive"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let list = call(&app, "GET", &base, c, None, None).await.body;
    assert_eq!(list[0]["segment_id"], seg_id.as_str());
    // Editing text with the old link still works.
    let r = call(&app, "PATCH", &uri, c, Some(changed), Some("5")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    for _ in 0..3 {
        assert_eq!(
            call(&app, "POST", &base, c, None, None).await.status,
            StatusCode::CREATED
        );
    }
    let r = call(&app, "POST", &base, c, None, None).await;
    assert_eq!(r.body["error"]["details"]["field"], "offers");

    let stranger = register(&app, "stranger@example.com").await;
    assert_eq!(
        call(&app, "GET", &base, Some(&stranger), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "POST", &base, Some(&stranger), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let r = call(
        &app,
        "PATCH",
        &uri,
        Some(&stranger),
        Some(json!({})),
        Some("5"),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Фундамент ключевых слов · Компания».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_keyword_foundation(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/keywords");
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let status = |body: &Value| {
        assert_eq!(body["blocks"][7]["key"], "keyword-foundation");
        body["blocks"][7]["status"].clone()
    };

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["can_generate"], false);
    assert_eq!(r.body["keywords"], json!([]));
    let r = call(&app, "POST", &format!("{base}/generate"), c, None, None).await;
    assert_eq!(r.body["error"]["details"]["field"], "strategy");
    assert_eq!(
        status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "not_started"
    );

    let pos = format!("/api/projects/{project}/positioning");
    call(
        &app,
        "PUT",
        &pos,
        c,
        Some(json!({"unified": "Авторская одежда для детей из винтажных тканей"})),
        Some("0"),
    )
    .await;
    let r = call(&app, "POST", &format!("{base}/generate"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let n = r.body["keywords"].as_array().unwrap().len();
    assert!(n > 0 && n <= 15, "{n}");
    assert_eq!(r.body["last_generation_added"], n);
    assert_eq!(r.body["keywords"][0]["source"], "generated");
    assert_eq!(r.body["keywords"][0]["status"], "draft");
    assert_eq!(r.body["keywords"][0]["stale"], false);
    assert_eq!(r.body["total"], n);
    assert_eq!(r.body["confirmed"], 0);
    assert_eq!(
        status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );
    // A second run adds nothing new from the same text.
    let r = call(&app, "POST", &format!("{base}/generate"), c, None, None).await;
    assert_eq!(r.body["last_generation_added"], 0);
    assert_eq!(r.body["keywords"].as_array().unwrap().len(), n);

    // The strategy changed: drafts become stale.
    call(
        &app,
        "PUT",
        &pos,
        c,
        Some(json!({"unified": "Другая формулировка"})),
        Some("1"),
    )
    .await;
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["keywords"][0]["stale"], true);

    // Confirm all, remove one, add a manual row and edit it.
    let ids: Vec<String> = r.body["keywords"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k["id"].as_str().unwrap().to_string())
        .collect();
    for id in &ids[1..] {
        assert_eq!(
            call(&app, "POST", &format!("{base}/{id}/confirm"), c, None, None)
                .await
                .status,
            StatusCode::OK
        );
    }
    assert_eq!(
        call(&app, "DELETE", &format!("{base}/{}", ids[0]), c, None, None)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "ready"
    );
    let r = call(&app, "POST", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::CREATED);
    assert_eq!(
        (r.body["source"].clone(), r.body["status"].clone()),
        (json!("manual"), json!("confirmed"))
    );
    let manual = format!("{base}/{}", r.body["id"].as_str().unwrap());
    assert_eq!(
        call(&app, "PATCH", &manual, c, Some(json!({"value": "x"})), None)
            .await
            .status,
        StatusCode::PRECONDITION_REQUIRED
    );
    let r = call(
        &app,
        "PATCH",
        &manual,
        c,
        Some(json!({"value": "  купить платье "})),
        Some("1"),
    )
    .await;
    assert_eq!(r.body["value"], "купить платье");
    assert_eq!(
        call(
            &app,
            "PATCH",
            &manual,
            c,
            Some(json!({"value": "y"})),
            Some("1")
        )
        .await
        .status,
        StatusCode::CONFLICT
    );
    let r = call(
        &app,
        "PATCH",
        &manual,
        c,
        Some(json!({"value": "я".repeat(201)})),
        Some("2"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "value");

    // Import «add»: duplicates (case-insensitive) and empty rows are skipped; our format keeps source/status.
    let r = call(&app, "POST", &format!("{base}/import"), c, Some(json!({"mode": "add", "entries": [
        {"value": "Купить  ПЛАТЬЕ"}, {"value": " "}, {"value": "новая фраза"}, {"value": "Новая фраза"},
        {"value": "своя", "source": "manual", "status": "confirmed"}
    ]})), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["added"], 2);
    let ks = r.body["foundation"]["keywords"].as_array().unwrap();
    let last = &ks[ks.len() - 1];
    assert_eq!(
        (
            last["value"].clone(),
            last["source"].clone(),
            last["status"].clone()
        ),
        (json!("своя"), json!("manual"), json!("confirmed"))
    );
    assert_eq!(ks[ks.len() - 2]["source"], "imported");
    assert_eq!(ks[ks.len() - 2]["status"], "draft");
    // «replace».
    let r = call(
        &app,
        "POST",
        &format!("{base}/import"),
        c,
        Some(json!({"mode": "replace", "entries": [{"value": "одна"}]})),
        None,
    )
    .await;
    assert_eq!(
        r.body["foundation"]["keywords"].as_array().unwrap().len(),
        1
    );
    assert_eq!(r.body["foundation"]["last_generation_added"], Value::Null);

    let stranger = register(&app, "stranger@example.com").await;
    let s = Some(stranger.as_str());
    assert_eq!(
        call(&app, "GET", &base, s, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "POST", &base, s, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "POST", &format!("{base}/generate"), s, None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let r = call(
        &app,
        "POST",
        &format!("{base}/import"),
        s,
        Some(json!({"mode": "add", "entries": []})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn marketing_system_save_and_status(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/marketing-system");
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let block = |body: &Value| body["blocks"][8]["status"].clone();

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["version"], 0);
    assert_eq!(r.body["infra"].as_array().unwrap().len(), 13);
    assert_eq!(r.body["channels"].as_array().unwrap().len(), 15);
    assert_eq!(r.body["infra"][0]["name"], "Яндекс Метрика");
    let s = call(&app, "GET", &status_uri, c, None, None).await.body;
    assert_eq!(s["blocks"][8]["key"], "marketing-system");
    assert_eq!(block(&s), "not_started");

    let body = json!({
        "platform": {"fixed": {"contacts": " https://a.ru/contacts "}},
        "infra": [{"key": "crm", "status": "broken", "comment": " нет воронки "}, {"name": " Roistat ", "status": "works"}],
        "channels": [{"key": "seo", "status": "works"}, {"channel": "SMM", "platform": "Дзен", "kind": "Статьи", "materials": "тексты"}],
    });
    let r = call(&app, "PUT", &uri, c, Some(body.clone()), Some("0")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["infra"][2]["status"], "broken");
    assert_eq!(r.body["infra"][2]["comment"], "нет воронки");
    assert_eq!(r.body["infra"][13]["name"], "Roistat");
    assert_eq!(r.body["infra"][13]["key"], Value::Null);
    assert_eq!(r.body["channels"][15]["platform"], "Дзен");
    assert_eq!(
        block(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );

    let r = call(&app, "PUT", &uri, c, Some(body), Some("0")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 1);
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"platform": {}, "infra": [{"key": "nope"}], "channels": []})),
        Some("1"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "key");
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"platform": {"fixed": {"home": "x"}}, "infra": [], "channels": []})),
        Some("1"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "fixed");

    let current = call(&app, "GET", &uri, c, None, None).await.body;
    let all = |section: &str| -> Vec<Value> {
        current[section]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                let mut row = row.clone();
                row["status"] = json!("not_needed");
                row
            })
            .collect()
    };
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"platform": {"fixed": {"contacts": "https://a.ru/contacts"}}, "infra": all("infra"), "channels": all("channels")})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["version"], 2);
    assert_eq!(r.body["infra"].as_array().unwrap().len(), 14);
    assert_eq!(r.body["platform"]["hub_name"], "Каталог (Хаб)");
    // «Платформа» is not filled yet.
    assert_eq!(
        block(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );

    // Platform: the passport website is the home page; a category of the catalog needs its URL.
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        c,
        Some(json!({"website": "a.ru", "timezone": "Europe/Moscow"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let category = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/categories"),
        c,
        Some(json!({"name": "Платья"})),
        None,
    )
    .await;
    assert_eq!(category.status, StatusCode::CREATED, "{:?}", category.body);
    let category_id = category.body["id"].as_str().unwrap().to_owned();
    let mut platform = json!({
        "hub_name": "Каталог",
        "fixed": {"catalog": "https://a.ru/catalog", "contacts": "https://a.ru/contacts", "about": "https://a.ru/about",
            "blog": "https://a.ru/blog", "delivery": "https://a.ru/delivery"},
        "categories": {},
        "pages": [{"id": "0193a000-0000-7000-8000-000000000001", "name": " Акция ", "group": "commercial", "page_type": "landing", "url": "/akciya"}],
        "legal": {"processes_personal_data": true, "data_basis": "contract", "audience": "b2c", "sale_type": "shipped_goods",
            "distance_goods": true, "site_functions": "own_shop"},
    });
    let put = |platform: &Value, version: &str| {
        let body =
            json!({"platform": platform, "infra": all("infra"), "channels": all("channels")});
        let version = version.to_owned();
        let app = app.clone();
        let uri = uri.clone();
        let cookie = cookie.clone();
        async move {
            call(
                &app,
                "PUT",
                &uri,
                Some(cookie.as_str()),
                Some(body),
                Some(&version),
            )
            .await
        }
    };
    let r = put(&platform, "2").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let model = &r.body["platform"]["legal_model"];
    assert_eq!(model["required"], 6, "{model:?}");
    assert_eq!(model["unknown"], 0);
    // privacy, offer, returns, company_details (→ contacts), delivery, payment (→ delivery).
    assert_eq!(model["urls_total"], 6);
    assert_eq!(model["urls_done"], 3);
    assert_eq!(r.body["platform"]["pages"][0]["name"], "Акция");
    assert_eq!(
        block(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );
    platform["categories"] = json!({category_id: "https://a.ru/platya"});
    platform["fixed"]["privacy"] = json!("https://a.ru/privacy");
    platform["fixed"]["offer"] = json!("https://a.ru/offer");
    platform["fixed"]["returns"] = json!("https://a.ru/returns");
    let r = put(&platform, "3").await;
    assert_eq!(r.body["platform"]["legal_model"]["urls_done"], 6);
    assert_eq!(
        block(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "ready"
    );

    let stranger = register(&app, "stranger@example.com").await;
    let r = call(&app, "GET", &uri, Some(&stranger), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_jtbd_and_status(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let product = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Эфиопия"})),
        None,
    )
    .await;
    let product_id = product.body["id"].as_str().unwrap().to_owned();
    let list_uri = format!("/api/projects/{project}/products/{product_id}/jtbd");
    let product_status = |body: &Value| body["products"][0]["status"].clone();
    assert_eq!(
        product_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "not_started"
    );

    let r = call(&app, "POST", &list_uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    assert_eq!(r.body["sentence"], "Когда …, клиент хочет …, чтобы ….");
    let id = r.body["id"].as_str().unwrap().to_owned();
    let item_uri = format!("/api/projects/{project}/jtbd/{id}");
    let r = call(
        &app,
        "PATCH",
        &item_uri,
        c,
        Some(json!({"situation": " утром ", "desired_action": "взбодриться", "result": "успеть на работу"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["sentence"],
        "Когда утром, клиент хочет взбодриться, чтобы успеть на работу."
    );
    assert_eq!(
        product_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );
    let selection_uri = format!("/api/projects/{project}/product-selection");
    let sidebar_uri = format!("/api/projects/{project}/sidebar");
    for (product_id, expected_status, expected_progress) in [
        (None, "not_started", 6),
        (Some(product_id.as_str()), "in_progress", 11),
        (None, "not_started", 6),
    ] {
        let saved = call(
            &app,
            "PUT",
            &selection_uri,
            c,
            Some(json!({ "uncategorized": true, "product_id": product_id })),
            None,
        )
        .await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
        let page = call(&app, "GET", &status_uri, c, None, None).await;
        let sidebar = call(&app, "GET", &sidebar_uri, c, None, None).await;
        assert_eq!(page.status, StatusCode::OK, "{:?}", page.body);
        assert_eq!(sidebar.status, StatusCode::OK, "{:?}", sidebar.body);
        let blocks = page.body["blocks"].as_array().unwrap();
        let product = blocks
            .iter()
            .find(|block| block["key"] == "product")
            .unwrap();
        assert_eq!(product["status"], expected_status);
        assert_eq!(page.body["progress"], expected_progress);
        assert_eq!(sidebar.body[0]["progress"], expected_progress);
        assert_eq!(sidebar.body[0]["blocks"], 9);
        assert_eq!(
            blocks
                .iter()
                .filter(|block| block["counted"] == true)
                .count(),
            9
        );
    }

    let r = call(&app, "PATCH", &item_uri, c, Some(json!({})), Some("1")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 2);

    for _ in 0..3 {
        assert_eq!(
            call(&app, "POST", &list_uri, c, None, None).await.status,
            StatusCode::CREATED
        );
    }
    let r = call(&app, "POST", &list_uri, c, None, None).await;
    assert_eq!(r.body["error"]["details"]["field"], "jtbd");
    assert_eq!(
        call(&app, "GET", &list_uri, c, None, None)
            .await
            .body
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(
        call(&app, "DELETE", &item_uri, c, None, None).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(&app, "GET", &list_uri, c, None, None)
            .await
            .body
            .as_array()
            .unwrap()
            .len(),
        3
    );

    let stranger = register(&app, "stranger@example.com").await;
    let r = call(&app, "GET", &list_uri, Some(&stranger), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "POST", &list_uri, Some(&stranger), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_segments_and_positioning(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let product = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Эфиопия"})),
        None,
    )
    .await;
    let product_id = product.body["id"].as_str().unwrap().to_owned();
    let product_status = |body: &Value| body["products"][0]["status"].clone();
    let seg_base = format!("/api/projects/{project}/segments");
    let a = call(&app, "POST", &seg_base, c, Some(json!({})), None)
        .await
        .body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let b = call(&app, "POST", &seg_base, c, Some(json!({})), None)
        .await
        .body["id"]
        .as_str()
        .unwrap()
        .to_owned();

    // Segments: «Все сегменты» by default.
    let uri = format!("/api/projects/{project}/products/{product_id}/segments");
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body,
        json!({"all": true, "segment_ids": [a, b], "version": 0})
    );
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"segment_ids": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "segment_ids");
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"segment_ids": [b]})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body,
        json!({"all": false, "segment_ids": [b], "version": 1})
    );
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"segment_ids": [a]})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 1);
    // Only the chosen segment counts for the product.
    call(
        &app,
        "PATCH",
        &format!("{seg_base}/{a}"),
        c,
        Some(json!({"unified": "Горожане"})),
        Some("1"),
    )
    .await;
    assert_eq!(
        product_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "not_started"
    );
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"segment_ids": [b, a]})),
        Some("1"),
    )
    .await;
    assert_eq!(
        r.body,
        json!({"all": true, "segment_ids": [a, b], "version": 2})
    );
    assert_eq!(
        product_status(&call(&app, "GET", &status_uri, c, None, None).await.body),
        "in_progress"
    );

    // Positioning: inherits the company's until the product has its own.
    let uri = format!("/api/projects/{project}/products/{product_id}/positioning");
    call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/positioning"),
        c,
        Some(json!({"unified": "Мы всего лишь №2"})),
        Some("0"),
    )
    .await;
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["own"], Value::Null);
    assert_eq!(r.body["company"]["unified"], "Мы всего лишь №2");
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"category": " зерно "})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["category"], "зерно");
    assert_eq!(r.body["version"], 1);
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["own"]["category"], "зерно");
    let r = call(&app, "DELETE", &uri, c, None, Some("7")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let r = call(&app, "DELETE", &uri, c, None, Some("1")).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert_eq!(
        call(&app, "GET", &uri, c, None, None).await.body["own"],
        Value::Null
    );

    let stranger = register(&app, "stranger@example.com").await;
    let r = call(&app, "GET", &uri, Some(&stranger), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_usp_and_offers(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let product = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Эфиопия"})),
        None,
    )
    .await;
    let product_id = product.body["id"].as_str().unwrap().to_owned();

    // УТП: none until written; never inherits the company's.
    call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/usp"),
        c,
        Some(json!({"unified": "Компания"})),
        Some("0"),
    )
    .await;
    let uri = format!("/api/projects/{project}/products/{product_id}/usp");
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["version"], 0);
    assert_eq!(r.body["unified"], Value::Null);
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"unified": " Пицца за 30 минут "})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["unified"], "Пицца за 30 минут");
    let r = call(&app, "PUT", &uri, c, Some(json!({})), Some("0")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 1);
    assert_eq!(
        call(&app, "DELETE", &uri, c, None, Some("1")).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(&app, "GET", &uri, c, None, None).await.body["version"],
        0
    );

    // Offers: ≤ 3 per product.
    let list = format!("/api/projects/{project}/products/{product_id}/offers");
    let r = call(&app, "POST", &list, c, None, None).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let id = r.body["id"].as_str().unwrap().to_owned();
    let item = format!("/api/projects/{project}/product-offers/{id}");
    let r = call(
        &app,
        "PATCH",
        &item,
        c,
        Some(json!({"unified": "Гарантия", "cta_primary": " Купить ", "cta_secondary": "я".repeat(201)})),
        Some("1"),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "cta_secondary");
    let r = call(
        &app,
        "PATCH",
        &item,
        c,
        Some(json!({"unified": "Гарантия", "cta_primary": " Купить "})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["cta_primary"], "Купить");
    assert_eq!(
        call(&app, "PATCH", &item, c, Some(json!({})), Some("1"))
            .await
            .status,
        StatusCode::CONFLICT
    );
    for _ in 0..2 {
        assert_eq!(
            call(&app, "POST", &list, c, None, None).await.status,
            StatusCode::CREATED
        );
    }
    let r = call(&app, "POST", &list, c, None, None).await;
    assert_eq!(r.body["error"]["details"]["field"], "offers");
    let all = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/product-offers"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(all.body.as_array().unwrap().len(), 3);
    assert_eq!(
        call(&app, "DELETE", &item, c, None, None).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(&app, "GET", &list, c, None, None)
            .await
            .body
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let stranger = register(&app, "stranger@example.com").await;
    assert_eq!(
        call(&app, "GET", &list, Some(&stranger), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "GET", &uri, Some(&stranger), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_keyword_foundation(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let products_uri = format!("/api/projects/{project}/products");
    let mut ids = Vec::new();
    for name in ["Эфиопия", "Бразилия"] {
        let r = call(
            &app,
            "POST",
            &products_uri,
            c,
            Some(json!({"name": name})),
            None,
        )
        .await;
        ids.push(r.body["id"].as_str().unwrap().to_owned());
    }
    let (a, b) = (ids[0].clone(), ids[1].clone());
    let kw = |p: &str| format!("/api/projects/{project}/products/{p}/keywords");
    let status_uri = format!("/api/projects/{project}/starting-point/status");
    let product_status = |body: &Value, id: &str| {
        body["products"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["product_id"] == id)
            .unwrap()["status"]
            .clone()
    };

    // Nothing to generate from yet; the company list stays separate.
    let r = call(&app, "GET", &kw(&a), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["can_generate"], false);
    let r = call(&app, "POST", &format!("{}/generate", kw(&a)), c, None, None).await;
    assert_eq!(r.body["error"]["details"]["field"], "strategy");

    // Generate from the product's own УТП.
    call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/products/{a}/usp"),
        c,
        Some(json!({"unified": "Свежий кофе в зёрнах"})),
        Some("0"),
    )
    .await;
    let r = call(&app, "POST", &format!("{}/generate", kw(&a)), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["last_generation_added"], 3);
    let values: Vec<&str> = r.body["keywords"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k["value"].as_str().unwrap())
        .collect();
    assert!(values.contains(&"кофе зернах"), "{values:?}");
    assert_eq!(
        call(
            &app,
            "GET",
            &format!("/api/projects/{project}/keywords"),
            c,
            None,
            None
        )
        .await
        .body["total"],
        0
    );
    assert_eq!(
        product_status(
            &call(&app, "GET", &status_uri, c, None, None).await.body,
            &a
        ),
        "in_progress"
    );

    // Product B adds the same phrase: both see the overlap.
    let row = call(&app, "POST", &kw(&b), c, None, None).await;
    assert_eq!(row.status, StatusCode::CREATED);
    let b_kw = row.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/keywords/{b_kw}"),
        c,
        Some(json!({"value": "Кофе  зёрнах"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &kw(&b), c, None, None).await;
    let overlaps = &r.body["keywords"][0]["overlaps"];
    assert_eq!(overlaps[0]["product_name"], "Эфиопия");
    assert_eq!(overlaps[0]["kind"], "exact");
    assert_eq!(r.body["confirmed"], 1);

    // Pin it to A: B no longer counts it.
    let r = call(
        &app,
        "POST",
        &format!("{}/{b_kw}/owner", kw(&b)),
        c,
        Some(json!({"product_id": a})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["keywords"][0]["owner_product_id"], a.as_str());
    assert_eq!(r.body["confirmed"], 0);
    assert_eq!(r.body["total"], 0);
    let r = call(
        &app,
        "POST",
        &format!("{}/{b_kw}/owner", kw(&b)),
        c,
        Some(json!({"product_id": "00000000-0000-0000-0000-000000000000"})),
        None,
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "product_id");

    // Confirming a phrase of A makes its keyword part complete.
    let first = call(&app, "GET", &kw(&a), c, None, None).await.body["keywords"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    call(
        &app,
        "POST",
        &format!("/api/projects/{project}/keywords/{first}/confirm"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(
        call(&app, "GET", &kw(&a), c, None, None).await.body["confirmed"],
        1
    );

    let stranger = register(&app, "stranger@example.com").await;
    assert_eq!(
        call(&app, "GET", &kw(&a), Some(&stranger), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_description_draft_and_approval(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let product = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Эфиопия", "description": "Зерно из Сидамо."})),
        None,
    )
    .await;
    let product_id = product.body["id"].as_str().unwrap().to_owned();
    let uri = format!("/api/projects/{project}/products/{product_id}/description");

    // Nothing saved: the synthesis from the catalog is the draft.
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["draft"], "Эфиопия — зерно из Сидамо.");
    assert_eq!(r.body["proposal"], "Эфиопия — зерно из Сидамо.");
    assert_eq!(r.body["sources"], json!(["Каталог"]));
    assert_eq!(
        (r.body["status"].as_str(), r.body["note"].as_str()),
        (Some("in_progress"), Some("draft"))
    );
    assert_eq!(r.body["version"], 0);

    // A cleared draft stays cleared.
    let r = call(&app, "PUT", &uri, c, Some(json!({"text": ""})), Some("0")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        (r.body["draft"].as_str(), r.body["version"].as_i64()),
        (Some(""), Some(1))
    );
    assert_eq!(r.body["needs_approval"], false);
    let r = call(&app, "PUT", &uri, c, Some(json!({"text": "x"})), Some("0")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);

    // Approve: empty → 422; then approved and unedited → ready.
    let approve = format!("{uri}/approve");
    let r = call(
        &app,
        "POST",
        &approve,
        c,
        Some(json!({"text": "  "})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"]["details"]["field"], "text");
    let r = call(
        &app,
        "POST",
        &approve,
        c,
        Some(json!({"text": " Текст. "})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        (
            r.body["draft"].as_str(),
            r.body["approved"].as_str(),
            r.body["status"].as_str()
        ),
        (Some("Текст."), Some("Текст."), Some("ready"))
    );

    // A source change asks for review, but the product part stays complete.
    call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/products/{product_id}"),
        c,
        Some(json!({"name": "Эфиопия", "description": "Другое."})),
        Some(&product.body["version"].to_string()),
    )
    .await;
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(
        (
            r.body["status"].as_str(),
            r.body["note"].as_str(),
            r.body["needs_approval"].as_bool()
        ),
        (Some("in_progress"), Some("sources_changed"), Some(true))
    );

    // Editing after approval keeps the approved text; the source change still leads the note.
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"text": "Текст 2."})),
        Some("2"),
    )
    .await;
    assert_eq!(
        (r.body["approved"].as_str(), r.body["note"].as_str()),
        (Some("Текст."), Some("sources_changed"))
    );
    let missing = format!("/api/projects/{project}/products/{project}/description");
    assert_eq!(
        call(&app, "GET", &missing, c, None, None).await.status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn company_foundation_summary(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/company-foundation");

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(r.body["usp"]["status"], "not_required");
    assert_eq!(r.body["keyword_count"], "0 ключевых слов");
    assert_eq!(r.body["goals"], json!([]));

    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/brand-purpose"),
        c,
        Some(json!({"unified": " Помогать выбирать "})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["status"], "in_progress");
    assert_eq!(
        r.body["brand_purpose"],
        json!({"value": "Помогать выбирать", "status": "ready"})
    );

    // Segment → offer → primary CTA makes the summary ready.
    let seg = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/segments"),
        c,
        Some(json!({})),
        None,
    )
    .await;
    let seg_id = seg.body["id"].as_str().unwrap().to_string();
    let offer = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/offers"),
        c,
        None,
        None,
    )
    .await;
    let offer_id = offer.body["id"].as_str().unwrap().to_string();
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/offers/{offer_id}"),
        c,
        Some(json!({"segment_id": seg_id, "unified": "Гарантия", "cta_primary": "Купить"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["status"], "ready");
    assert_eq!(r.body["segments"][0]["primary"], true);
    assert_eq!(r.body["offers"][0]["segment_label"], "Основной сегмент");
    assert_eq!(r.body["offers"][0]["cta_primary"], "Купить");
    assert_eq!(r.body["offers"][0]["status"], "in_progress");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn platform_page_intents(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/marketing-system");

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let intents = &r.body["platform"]["page_intents"];
    assert_eq!(intents["fixed:home"]["label"], "Навигационное +1");
    assert_eq!(intents["fixed:catalog"]["label"], "Коммерческое +1");
    assert_eq!(intents["fixed:not_found"]["label"], "—");
    assert_eq!(intents["fixed:payment"]["label"], "Требует проверки");
    assert_eq!(intents["fixed:home"]["confidence_label"], "Высокая");

    // A hand-chosen intent wins; an unknown page key is refused.
    let body =
        |intents: Value| json!({"platform": {"intents": intents}, "infra": [], "channels": []});
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(body(json!({"fixed:payment": {"primary": "transactional", "secondary": ["transactional", "commercial"]}}))),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let payment = &r.body["platform"]["page_intents"]["fixed:payment"];
    assert_eq!(payment["label"], "Транзакционное +1");
    assert_eq!(payment["manual"], true);
    assert_eq!(
        r.body["platform"]["intents"]["fixed:payment"]["secondary"],
        json!(["commercial"])
    );
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(body(json!({"fixed:nope": {"primary": "commercial"}}))),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn company_demand_metrics(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/company-demand");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(r.body["progress"], "Добавьте ключевые слова");
    assert_eq!(r.body["totals"][3]["label"], "—");
    assert_eq!(r.body["totals"][5]["label"], "0.00");

    // Adding goes to the shared Gate 0 list as a confirmed phrase.
    let add = |v: &str| json!({"value": v});
    let r = call(
        &app,
        "POST",
        &format!("{base}/keywords"),
        c,
        Some(add("Купить пиццу")),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "POST",
        &format!("{base}/keywords"),
        c,
        Some(add("доставка пиццы")),
        None,
    )
    .await;
    assert_eq!(r.body["rows"].as_array().unwrap().len(), 2);
    assert_eq!(r.body["status"], "in_progress");
    assert_eq!(r.body["progress"], "Метрики заполнены: 0 из 2 слов");
    let r = call(
        &app,
        "POST",
        &format!("{base}/keywords"),
        c,
        Some(add("купить  пиццу")),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"]["message"], "Это слово уже есть в списке");
    let r = call(
        &app,
        "POST",
        &format!("{base}/keywords"),
        c,
        Some(add("  ")),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let kw = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/keywords"),
        c,
        None,
        None,
    )
    .await;
    assert!(
        kw.body.to_string().contains("доставка пиццы"),
        "{:?}",
        kw.body
    );

    // A metric of a current word; an unknown word is refused.
    let metric = |key: &str, m: &str, v: &str| json!({"key": key, "metric": m, "value": v});
    let r = call(
        &app,
        "PUT",
        &format!("{base}/metric"),
        c,
        Some(metric("купить пиццу", "vol", " 100 ")),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["rows"][0]["values"][0], "100");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/metric"),
        c,
        Some(metric("нет такого", "vol", "1")),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Import: only current words, a missing column keeps the stored value.
    let rows = json!([
        ["Отчёт"],
        [
            "Фраза",
            "Количество запросов",
            "Переходы в месяц",
            "Цена клика",
            "Ставка",
            "Бюджет"
        ],
        ["купить пиццу", "10", "4", "20", "25", "80"],
        ["доставка пиццы", "5", "6", "30", "35", "180"],
        ["пицца рядом", "1", "1", "1", "1", "1"],
        ["Итого", "15"]
    ]);
    let r = call(
        &app,
        "POST",
        &format!("{base}/import"),
        c,
        Some(json!({"file_name": "f.csv", "rows": rows})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["rows"][0]["values"],
        json!(["100", "10", "4", "20", "25", "80"])
    );
    assert_eq!(r.body["last_import"]["applied"], 2);
    assert_eq!(
        r.body["last_import"]["unmatched"],
        json!([{"phrase": "пицца рядом", "row": 5, "reason": "not_in_list"}])
    );
    // (20·4 + 30·6) / 10 = 26.
    assert_eq!(r.body["totals"][3]["label"], "26");
    assert_eq!(r.body["totals"][5]["label"], "260.00");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/metric"),
        c,
        Some(metric("доставка пиццы", "vol", "0")),
        None,
    )
    .await;
    assert_eq!(r.body["status"], "ready");
    assert_eq!(r.body["progress"], "Метрики заполнены: 2 из 2 слов");

    // «×» removes the word everywhere; it comes back with its metrics.
    let r = call(
        &app,
        "POST",
        &format!("{base}/keywords/remove"),
        c,
        Some(json!({"key": "купить пиццу"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["rows"].as_array().unwrap().len(), 1);
    let r = call(
        &app,
        "POST",
        &format!("{base}/keywords"),
        c,
        Some(add("купить пиццу")),
        None,
    )
    .await;
    assert_eq!(r.body["rows"][1]["values"][0], "100");

    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_launch_prepares_each_placement(pool: PgPool) {
    let app = yandex_app(pool.clone(), "http://127.0.0.1:1");
    let (cookie, project) =
        yandex_project(&app, "company-launch@example.com", "https://shop.example/").await;
    let project_id: uuid::Uuid = project.parse().unwrap();
    let c = Some(cookie.as_str());
    let root = format!("/api/projects/{project}");
    let launch = format!("{root}/implementation/company-launch");
    let category = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Коллекции"})),
        None,
    )
    .await;
    let category = category.body["id"].as_str().unwrap();
    let product = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({"name":"Коза","continuum":"pure_product","primary_category_id":category})),
        None,
    )
    .await;
    let product = product.body["id"].as_str().unwrap();
    let product_id = product.parse().unwrap();
    let saved_pages = call(&app, "PUT", &format!("{root}/marketing-system"), c,
        Some(json!({"platform":{"categories":{category:"/kollekcii?set=1&utm_source=existing#offer"},
            "fixed":{"catalog":"/catalog"},"products":{product:"https://shop.example/simvol-2027-koza"}},
            "infra":[],"channels":[]})), Some("0")).await;
    assert_eq!(saved_pages.status, StatusCode::OK, "{:?}", saved_pages.body);
    guru_db::product_yandex::save_goal(
        &pool,
        project_id,
        product_id,
        Some(&guru_db::product_yandex::Goal {
            counter: "476".to_owned(),
            id: "999".to_owned(),
            name: "Цель Козы".to_owned(),
        }),
    )
    .await
    .unwrap();

    let offer = call(&app, "POST", &format!("{root}/offers"), c, None, None).await;
    let offer_id = offer.body["id"].as_str().unwrap();
    let offer = call(
        &app,
        "PATCH",
        &format!("{root}/offers/{offer_id}"),
        c,
        Some(json!({"unified":"Авторские подарки"})),
        Some("1"),
    )
    .await;
    assert_eq!(offer.status, StatusCode::OK, "{:?}", offer.body);
    let phrase = "авторские подарки на заказ";
    let demand = call(
        &app,
        "POST",
        &format!("{root}/company-demand/keywords"),
        c,
        Some(json!({"value":phrase})),
        None,
    )
    .await;
    assert_eq!(demand.status, StatusCode::OK, "{:?}", demand.body);
    let mark = call(
        &app,
        "PUT",
        &format!("{root}/company-comparison/phrase"),
        c,
        Some(json!({"key":phrase,"relevance":"high"})),
        None,
    )
    .await;
    assert_eq!(mark.status, StatusCode::OK, "{:?}", mark.body);
    let search = call(
        &app,
        "POST",
        &format!("{root}/implementation/company-search/groups"),
        c,
        Some(json!({"intent":"transactional","phrase_keys":[phrase]})),
        None,
    )
    .await;
    assert_eq!(search.status, StatusCode::OK, "{:?}", search.body);
    let search_id = search.body["intents"][0]["groups"][0]["id"]
        .as_str()
        .unwrap();
    let search_url = format!("{launch}/search/{search_id}");
    let other_placement = format!("{launch}/rsya/{search_id}");
    let rsya_workspace = format!("{root}/implementation/company-rsya");
    let search_workspace = format!("{root}/implementation/company-search");
    let read = |url| call(&app, "GET", url, c, None, None);
    let before = read(&search_url).await;
    assert_eq!(before.status, StatusCode::OK, "{:?}", before.body);
    assert_eq!(before.body["version"], 0);
    assert_eq!(before.body["goal_issue"], "counter_missing");
    assert_eq!(before.body["goal"], Value::Null);
    assert_eq!(before.body["final_url"], Value::Null);
    assert!(
        before.body["issues"]
            .as_array()
            .unwrap()
            .contains(&json!("page_missing"))
    );
    assert_eq!(read(&search_url).await.body["version"], 0);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("select count(*) from company_group_launch")
            .fetch_one(&pool)
            .await
            .unwrap(),
        0
    );

    let page = format!("category:{category}");
    let utm = "utm_source=attempted&utm_medium=cpc&utm_content={ad_id}";
    let setup = json!({"headline":"Заголовок","ad_text":"  Мой текст\nСтрока 2  ","offer_id":offer_id,
        "page_key":page,"utm_template":utm,"period_start":"2026-12-10","period_end":"2026-12-19",
        "strategy":"Ручная","budget":"4800,00"});
    let save_search = |version, settings: Value| {
        call(
            &app,
            "PUT",
            &search_url,
            c,
            Some(json!({"version":version,"settings":settings})),
            None,
        )
    };
    let mut wrong = setup.clone();
    wrong["page_key"] = json!(format!("product:{product}"));
    assert_eq!(
        save_search(0, wrong).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let saved = save_search(0, setup.clone()).await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    let expected_url = "https://shop.example/kollekcii?set=1&utm_source=existing&utm_medium=cpc&utm_content={ad_id}#offer";
    assert_eq!(saved.body["final_url"], expected_url);
    assert_eq!(saved.body["settings"], setup);
    assert_eq!(
        save_search(0, setup.clone()).await.status,
        StatusCode::CONFLICT
    );
    assert_eq!(read(&search_url).await.body["settings"], setup);
    assert_eq!(read(&other_placement).await.status, StatusCode::NOT_FOUND);

    for (source, resource_id) in [("direct", "77"), ("metrika", "476")] {
        sqlx::query(
            "insert into oauth_accounts
             (id, project_id, source, connected_by, client_id, account_id, scopes,
              access_token, refresh_token, expires_at, resource_id, resource_target, access, checked_at)
             select $1, $2, $3, id, 'test-client', '7', 'read',
                    ''::bytea, ''::bytea, now(), $4, 'https://shop.example/', 'available', now()
             from users where email = 'company-launch@example.com'",
        ).bind(uuid::Uuid::new_v4()).bind(project_id).bind(source).bind(resource_id).execute(&pool).await.unwrap();
    }
    let mut goal = guru_db::metrika_company::Values {
        primary_goal_id: Some("117".to_owned()),
        primary_goal_counter: Some("9999".to_owned()),
        primary_goal_name: Some("Основная заявка".to_owned()),
        primary_goal_state: Some("works".to_owned()),
        ..Default::default()
    };
    guru_db::metrika_company::save(&pool, project_id, &goal)
        .await
        .unwrap();
    let linked = read(&search_url).await;
    assert_eq!(linked.body["direct"]["cabinet_id"], "77");
    assert_eq!(linked.body["direct"]["personal"], "confirmed");
    assert_eq!(linked.body["counter_id"], "476");
    assert_eq!(linked.body["goal_issue"], "wrong_counter");
    assert_eq!(linked.body["goal"], Value::Null);
    goal.primary_goal_counter = Some("476".to_owned());
    guru_db::metrika_company::save(&pool, project_id, &goal)
        .await
        .unwrap();
    assert_eq!(read(&search_url).await.body["goal"]["id"], "117");

    let segment = call(
        &app,
        "POST",
        &format!("{root}/segments"),
        c,
        Some(json!({"name":"Частные покупатели"})),
        None,
    )
    .await;
    let segment = &segment.body["id"];
    let rsya = call(&app, "POST", &format!("{root}/implementation/company-rsya/groups"), c,
        Some(json!({"name":"Покупатели","segment_id":segment,"page_key":"fixed:catalog","interests":"Ручные интересы"})), None).await;
    assert_eq!(rsya.status, StatusCode::OK, "{:?}", rsya.body);
    let rsya_id = rsya.body["groups"][0]["id"].as_str().unwrap();
    let rsya_url = format!("{launch}/rsya/{rsya_id}");
    let preview = read(&rsya_url).await;
    assert_eq!(preview.body["version"], 0);
    assert_eq!(preview.body["page"]["url"], "https://shop.example/catalog");
    assert!(
        preview.body["final_url"]
            .as_str()
            .unwrap()
            .contains("utm_term={source}")
    );
    let edit_rsya = |page_key: Value| {
        call(
            &app,
            "PUT",
            &rsya_url,
            c,
            Some(json!({"version":0,"settings":{
                "headline":"РСЯ","ad_text":"Наши коллекции","offer_id":offer_id,"page_key":page_key,
                "utm_template":"","strategy":"","budget":"",
            }})),
            None,
        )
    };
    assert_eq!(
        edit_rsya(json!(page)).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let saved_rsya = edit_rsya(Value::Null).await;
    assert_eq!(saved_rsya.status, StatusCode::OK, "{:?}", saved_rsya.body);
    assert_eq!(saved_rsya.body["final_url"], "https://shop.example/catalog");
    assert_eq!(read(&search_url).await.body["final_url"], expected_url);
    assert_eq!(
        read(&rsya_workspace).await.body["groups"],
        rsya.body["groups"]
    );
    assert_eq!(
        read(&search_workspace).await.body["intents"],
        search.body["intents"]
    );

    // #113: the draft can hold images with warnings, and only its own launch reads them.
    assert!(
        saved_rsya.body["issues"]
            .as_array()
            .unwrap()
            .contains(&json!("image_missing"))
    );
    let save_images = |version, settings: Value| {
        call(
            &app,
            "PUT",
            &rsya_url,
            c,
            Some(json!({"version":version,"settings":settings})),
            None,
        )
    };
    let image_id = uuid::Uuid::new_v4();
    let mut creative = saved_rsya.body["settings"].clone();
    creative["ad_images"] = json!({
        "images":[{"id":image_id,"url":"https://shop.example/collection.png",
            "name":"Коллекция", "width":200, "height":200, "link":true}],
        "preview_image":image_id
    });
    let invalid = save_images(1, creative.clone()).await;
    assert_eq!(invalid.status, StatusCode::OK, "{:?}", invalid.body);
    assert_eq!(
        invalid.body["image_checks"][0]["issues"],
        json!(["too_small"])
    );
    assert!(
        invalid.body["issues"]
            .as_array()
            .unwrap()
            .contains(&json!("images_need_review"))
    );

    creative["ad_images"]["images"][0]["width"] = json!(800);
    creative["ad_images"]["images"][0]["height"] = json!(800);
    let valid = save_images(2, creative.clone()).await;
    assert_eq!(valid.status, StatusCode::OK, "{:?}", valid.body);
    assert_eq!(valid.body["image_checks"][0]["issues"], json!([]));
    assert_eq!(valid.body["issues"], json!([]));
    assert_eq!(valid.body["settings"]["headline"], "РСЯ");
    assert_eq!(valid.body["settings"]["ad_text"], "Наши коллекции");
    assert_eq!(valid.body["final_url"], saved_rsya.body["final_url"]);

    let mut legacy_edit = saved_rsya.body["settings"].clone();
    legacy_edit["strategy"] = json!("Ручная");
    let old_client = save_images(3, legacy_edit).await;
    assert_eq!(old_client.status, StatusCode::OK, "{:?}", old_client.body);
    assert_eq!(
        old_client.body["settings"]["ad_images"],
        valid.body["settings"]["ad_images"]
    );
    assert_eq!(read(&rsya_url).await.body, old_client.body);
    assert_eq!(
        save_images(2, creative.clone()).await.status,
        StatusCode::CONFLICT
    );

    let mut with_videos = old_client.body["settings"].clone();
    with_videos["ad_videos"] = json!({"vertical":"https://shop.example/vertical.mp4","square":"https://shop.example/square.mp4","wide":"https://shop.example/wide.mp4"});
    let mut unsafe_video = with_videos.clone();
    unsafe_video["ad_videos"]["wide"] = json!("javascript:alert(1)");
    assert_eq!(
        save_images(4, unsafe_video).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let videos = save_images(4, with_videos.clone()).await;
    assert_eq!(videos.status, StatusCode::OK, "{:?}", videos.body);
    assert_eq!(
        videos.body["settings"]["ad_videos"],
        with_videos["ad_videos"]
    );
    assert_eq!(
        videos.body["settings"]["ad_images"],
        old_client.body["settings"]["ad_images"]
    );
    assert_eq!(read(&rsya_url).await.body, videos.body);
    let legacy_save = save_images(5, old_client.body["settings"].clone()).await;
    assert_eq!(legacy_save.status, StatusCode::OK);
    assert_eq!(
        legacy_save.body["settings"]["ad_videos"],
        with_videos["ad_videos"]
    );

    let mut search_with_image = setup.clone();
    search_with_image["ad_images"] = creative["ad_images"].clone();
    assert_eq!(
        save_search(1, search_with_image).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(read(&search_url).await.body["settings"], setup);
    let second = call(&app, "POST", &format!("{root}/implementation/company-rsya/groups"), c,
        Some(json!({"name":"Вторая группа","segment_id":segment,"page_key":"fixed:catalog","interests":"Другие интересы"})), None).await;
    assert_eq!(second.status, StatusCode::OK, "{:?}", second.body);
    let second_id = second.body["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] != rsya_id)
        .unwrap()["id"]
        .as_str()
        .unwrap();
    let other_url = format!("{launch}/rsya/{second_id}");
    let other = read(&other_url).await;
    assert!(other.body["settings"].get("ad_images").is_none());
    assert_eq!(other.body["image_checks"], json!([]));

    // #56: a single approved campaign budget can sit behind multiple distinct plans.
    let search_plan = format!("{search_url}/plan");
    let rsya_plan = format!("{rsya_url}/plan");
    let post_plan = |url, body: Value| call(&app, "POST", url, c, Some(body), None);
    let draft = read(&search_plan).await;
    let campaign_key = uuid::Uuid::new_v4();
    assert_eq!(draft.body["missing"], json!([]));
    assert_eq!(draft.body["source"]["page"]["key"], page);
    assert_eq!(draft.body["source"]["goal"]["id"], "117");
    assert_eq!(draft.body["source"]["strategy"], "Ручная");
    let first = post_plan(
        &search_plan,
        json!({
            "revision":draft.body["revision"],
            "clicks":100,
            "shared_budget":{"kind":"approve","campaign_key":campaign_key,"name":"ЕПК Коллекции","budget":"-5000"}
        }),
    )
    .await;
    assert_eq!(first.status, StatusCode::UNPROCESSABLE_ENTITY);
    let initial_approval = json!({
        "revision":draft.body["revision"],
        "clicks":100,
        "shared_budget":{"kind":"approve","campaign_key":campaign_key,"name":"ЕПК Коллекции","budget":"5 000"}
    });
    let first = post_plan(&search_plan, initial_approval.clone()).await;
    assert_eq!(first.status, StatusCode::OK, "{:?}", first.body);
    let shared = &first.body["campaign_budgets"][0];
    assert_eq!(shared["snapshot"]["budget"], "5000");
    let retry = post_plan(&search_plan, initial_approval).await;
    assert_eq!(retry.status, StatusCode::OK, "{:?}", retry.body);
    assert_eq!(retry.body["campaign_budgets"].as_array().unwrap().len(), 1);
    assert_eq!(retry.body["versions"].as_array().unwrap().len(), 1);
    assert_eq!(first.body["versions"][0]["snapshot"]["budget"], Value::Null);
    assert_eq!(
        first.body["versions"][0]["snapshot"]["shared_budget_id"],
        shared["id"]
    );
    assert_eq!(first.body["versions"][0]["snapshot"]["clicks"], 100);
    assert_eq!(first.body["versions"][0]["snapshot"]["strategy"], "Ручная");
    assert_eq!(first.body["versions"][0]["snapshot"]["currency"], "RUB");
    assert!(first.body["versions"][0]["snapshot"]["vat_mode"].is_null());
    assert!(
        first.body["versions"][0]["snapshot"]
            .get("product_id")
            .is_none()
    );

    let rsya_draft = read(&rsya_url).await;
    let mut rsya_settings = rsya_draft.body["settings"].clone();
    rsya_settings["period_start"] = setup["period_start"].clone();
    rsya_settings["period_end"] = setup["period_end"].clone();
    rsya_settings["strategy"] = json!("Максимум конверсий");
    let prepared = call(
        &app,
        "PUT",
        &rsya_url,
        c,
        Some(json!({"version":rsya_draft.body["version"],"settings":rsya_settings})),
        None,
    )
    .await;
    assert_eq!(prepared.status, StatusCode::OK, "{:?}", prepared.body);
    let rsya_source = read(&rsya_plan).await;
    let rsya_approved = post_plan(
        &rsya_plan,
        json!({
            "revision":rsya_source.body["revision"],
            "vat_mode":"with_vat",
            "shared_budget":{"kind":"existing","version_id":shared["id"]}
        }),
    )
    .await;
    assert_eq!(
        rsya_approved.status,
        StatusCode::OK,
        "{:?}",
        rsya_approved.body
    );
    let rsya_snapshot = &rsya_approved.body["versions"][0]["snapshot"];
    assert_eq!(rsya_snapshot["placement"], "yandex_rsya");
    assert_eq!(rsya_snapshot["page"]["key"], "fixed:catalog");
    assert_eq!(rsya_snapshot["budget"], Value::Null);
    assert_eq!(rsya_snapshot["shared_budget_id"], shared["id"]);
    assert_eq!(rsya_snapshot["strategy"], "Максимум конверсий");
    assert_eq!(rsya_snapshot["vat_mode"], "with_vat");
    assert_eq!(rsya_snapshot["currency"], "RUB");

    let old = &first.body["versions"][0]["id"];
    let allocation = json!({
        "revision":draft.body["revision"],
        "expected_latest":old,
        "budget":"3000",
        "vat_mode":"without_vat",
        "comparison_confirmed":true,
        "clicks":100,
        "shared_budget":{"kind":"existing","version_id":shared["id"]}
    });
    let allocated = post_plan(&search_plan, allocation.clone()).await;
    assert_eq!(allocated.status, StatusCode::OK, "{:?}", allocated.body);
    assert_eq!(allocated.body["versions"][0]["snapshot"]["budget"], "3000");
    assert_eq!(
        allocated.body["versions"][0]["snapshot"]["vat_mode"],
        "without_vat"
    );
    assert_eq!(
        allocated.body["versions"][0]["snapshot"]["comparison"]["vat_mode"],
        "без НДС"
    );
    let search_status_url = format!("{search_url}/direct-status");
    let search_status = read(&search_status_url).await;
    assert_eq!(
        search_status.status,
        StatusCode::OK,
        "{:?}",
        search_status.body
    );
    assert_eq!(search_status.body["approved"]["strategy_text"], "Ручная");
    assert_eq!(search_status.body["approved"]["vat_mode"], "без НДС");
    assert_eq!(search_status.body["approved"]["currency"], "RUB");
    let rsya_status_url = format!("{rsya_url}/direct-status");
    let rsya_status = read(&rsya_status_url).await;
    assert_eq!(rsya_status.status, StatusCode::OK, "{:?}", rsya_status.body);
    assert_eq!(
        rsya_status.body["approved"]["strategy_text"],
        "Максимум конверсий"
    );
    assert_eq!(rsya_status.body["approved"]["vat_mode"], "с НДС");
    assert_eq!(allocated.body["versions"][1]["id"], *old);
    assert_eq!(
        allocated.body["versions"][1]["snapshot"]["budget"],
        Value::Null
    );
    let retried = post_plan(&search_plan, allocation.clone()).await;
    assert_eq!(retried.status, StatusCode::OK, "{:?}", retried.body);
    assert_eq!(retried.body["versions"].as_array().unwrap().len(), 2);
    assert_eq!(
        read(&rsya_plan).await.body["versions"][0]["snapshot"]["budget"],
        Value::Null
    );
    let shared_count: i64 = sqlx::query_scalar(
        "select count(*) from product_paid_plan_versions where project_id = $1 and placement = 'campaign'",
    ).bind(project_id).fetch_one(&pool).await.unwrap();
    assert_eq!(shared_count, 1);

    goal.primary_goal_id = Some("118".to_owned());
    guru_db::metrika_company::save(&pool, project_id, &goal)
        .await
        .unwrap();
    assert_eq!(
        post_plan(&search_plan, allocation).await.status,
        StatusCode::CONFLICT
    );
    let mut new_page = setup.clone();
    new_page["page_key"] = json!("fixed:catalog");
    new_page["strategy"] = json!("");
    assert_eq!(save_search(1, new_page).await.status, StatusCode::OK);
    let changed = read(&search_plan).await;
    assert_eq!(changed.body["source"]["page"]["key"], "fixed:catalog");
    assert_eq!(changed.body["source"]["goal"]["id"], "118");
    assert_eq!(changed.body["versions"][0]["snapshot"]["page"]["key"], page);
    assert_eq!(changed.body["versions"][0]["snapshot"]["goal"]["id"], "117");
    assert!(changed.body["source"]["strategy"].is_null());
    assert_eq!(
        changed.body["versions"][0]["snapshot"]["strategy"],
        "Ручная"
    );
    let new_version = post_plan(
        &search_plan,
        json!({
            "revision":changed.body["revision"],
            "expected_latest":changed.body["versions"][0]["id"],
            "budget":"4800",
            "vat_mode":"with_vat"
        }),
    )
    .await;
    assert_eq!(new_version.status, StatusCode::OK, "{:?}", new_version.body);
    assert_eq!(
        new_version.body["versions"][0]["snapshot"]["vat_mode"],
        "with_vat"
    );
    assert!(new_version.body["versions"][0]["snapshot"]["strategy"].is_null());
    assert_eq!(
        new_version.body["versions"][1]["snapshot"]["strategy"],
        "Ручная"
    );
    assert_eq!(
        new_version.body["versions"][1]["snapshot"]["vat_mode"],
        "without_vat"
    );
    assert_eq!(
        read(&search_plan).await.body["versions"],
        new_version.body["versions"]
    );
    assert_eq!(
        read(&rsya_plan).await.body["versions"],
        rsya_approved.body["versions"]
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_rsya_groups(pool: PgPool) {
    let app = app(pool.clone(), true);
    let cookie = register(&app, "company-rsya-groups@example.com").await;
    let project = new_project(&app, &cookie).await;
    let project_id: uuid::Uuid = project.parse().unwrap();
    let c = Some(cookie.as_str());
    let root = format!("/api/projects/{project}");
    let workspace = format!("{root}/implementation/company-rsya");
    let groups = format!("{workspace}/groups");
    let platform = format!("{root}/marketing-system");
    let read = || call(&app, "GET", &workspace, c, None, None);
    assert_eq!(read().await.body["competitor_domains"], json!([]));

    let segment = call(
        &app,
        "POST",
        &format!("{root}/segments"),
        c,
        Some(json!({"name":"Частные покупатели"})),
        None,
    )
    .await;
    assert_eq!(segment.status, StatusCode::CREATED, "{:?}", segment.body);
    let segment = &segment.body["id"];
    let offer = call(&app, "POST", &format!("{root}/offers"), c, None, None).await;
    let offer_id = offer.body["id"].as_str().unwrap();
    let saved_offer = call(
        &app,
        "PATCH",
        &format!("{root}/offers/{offer_id}"),
        c,
        Some(json!({"segment_id":segment,"unified":"Авторские подарки ручной работы"})),
        Some("1"),
    )
    .await;
    assert_eq!(saved_offer.status, StatusCode::OK, "{:?}", saved_offer.body);

    let category = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Коллекции"})),
        None,
    )
    .await;
    let category = category.body["id"].as_str().unwrap();
    let product = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({"name":"Коза","continuum":"pure_product","primary_category_id":category})),
        None,
    )
    .await;
    let product = product.body["id"].as_str().unwrap();
    let profile = call(
        &app,
        "PUT",
        &format!("{root}/profile"),
        c,
        Some(json!({"website":"https://k-apple.ru/"})),
        Some("0"),
    )
    .await;
    assert_eq!(profile.status, StatusCode::OK, "{:?}", profile.body);
    let page_key = format!("category:{category}");
    let platform_body = |category_url: &str| {
        json!({"platform":{
        "categories":{category:category_url},
        "products":{product:"https://k-apple.ru/simvol-2027-koza"},
        "pages":[{"id":uuid::Uuid::new_v4(),"group":"commercial","page_type":"product",
                    "name":"Страница товара","url":"https://k-apple.ru/product-only"}]},
        "infra":[],"channels":[]})
    };
    let saved_pages = call(
        &app,
        "PUT",
        &platform,
        c,
        Some(platform_body("/kollekcii?set=1")),
        Some("0"),
    )
    .await;
    assert_eq!(saved_pages.status, StatusCode::OK, "{:?}", saved_pages.body);

    let phrase = "авторские подарки";
    let demand = call(
        &app,
        "POST",
        &format!("{root}/company-demand/keywords"),
        c,
        Some(json!({"value":phrase})),
        None,
    )
    .await;
    assert_eq!(demand.status, StatusCode::OK, "{:?}", demand.body);
    for (domain, found) in [
        ("chudesnoeryadom.ru", phrase),
        ("https://www.chudesnoeryadom.ru/shop", phrase),
        ("berryhills-shop.com", phrase),
        ("barndecor.ru", phrase),
        ("old.example", "устаревшая фраза"),
    ] {
        sqlx::query("insert into company_competitors (id, project_id, domain, found) values ($1,$2,$3,array[$4]::text[])")
            .bind(guru_db::new_id()).bind(project_id).bind(domain).bind(found).execute(&pool).await.unwrap();
    }

    let sources = read().await;
    assert_eq!(sources.status, StatusCode::OK, "{:?}", sources.body);
    assert_eq!(
        sources.body["segments"][0],
        json!({"id":segment,"name":"Частные покупатели"})
    );
    assert_eq!(
        sources.body["offers"][0]["text"],
        "Авторские подарки ручной работы"
    );
    assert_eq!(
        sources.body["pages"],
        json!([
            {"key":"fixed:home","name":"Главная страница","url":"https://k-apple.ru/"},
            {"key":page_key,"name":"Коллекции","url":"https://k-apple.ru/kollekcii?set=1"}
        ])
    );
    assert_eq!(
        sources.body["competitor_domains"],
        json!(["chudesnoeryadom.ru", "berryhills-shop.com", "barndecor.ru"])
    );

    let input = |page: &str, interests: &str| json!({"name":"Покупатели","segment_id":segment,"page_key":page,"interests":interests});
    let create = |body: Value| call(&app, "POST", &groups, c, Some(body), None);
    assert_eq!(
        create(input(&format!("product:{product}"), ""))
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let saved = create(input(&page_key, "")).await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    assert_eq!(saved.body["groups"][0]["segment_id"], *segment);
    assert_eq!(saved.body["groups"][0]["page_key"], page_key);
    assert_eq!(saved.body["groups"][0]["interests"], "");
    let reopen = read().await;
    assert_eq!(reopen.body["groups"], saved.body["groups"]);
    let group = saved.body["groups"][0]["id"].as_str().unwrap();
    let update_url = format!("{groups}/{group}");
    let update = |version| {
        let mut body = input(&page_key, "Ручной список\nДомашний декор");
        body["version"] = json!(version);
        call(&app, "PUT", &update_url, c, Some(body), None)
    };
    let updated = update(1).await;
    assert_eq!(updated.status, StatusCode::OK, "{:?}", updated.body);
    assert_eq!(update(1).await.status, StatusCode::CONFLICT);

    let changed = call(
        &app,
        "PUT",
        &platform,
        c,
        Some(platform_body("/new-collections")),
        Some("1"),
    )
    .await;
    assert_eq!(changed.status, StatusCode::OK, "{:?}", changed.body);
    sqlx::query("update company_competitors set deleted_at = now() where project_id = $1")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();
    let reread = read().await;
    assert_eq!(
        reread.body["pages"][1]["url"],
        "https://k-apple.ru/new-collections"
    );
    assert_eq!(reread.body["competitor_domains"], json!([]));
    assert_eq!(reread.body["groups"], updated.body["groups"]);
    assert_eq!(
        reread.body["groups"][0]["interests"],
        "Ручной список\nДомашний декор"
    );
    let outsider = register(&app, "company-rsya-outsider@example.com").await;
    assert_eq!(
        call(&app, "GET", &workspace, Some(&outsider), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_search_groups(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "company-search-groups@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let root = format!("/api/projects/{project}");
    let workspace = format!("{root}/implementation/company-search");
    let groups = format!("{workspace}/groups");
    let demand = format!("{root}/company-demand");
    let comparison = format!("{root}/company-comparison");
    let get = |url| call(&app, "GET", url, c, None, None);
    let read = || get(&workspace);
    let first = "авторские подарки на заказ";
    let second = "подарки ручной работы на заказ";
    let third = "изделия ручной работы на заказ";
    let low = "купить шкатулку";
    let other = "подарки цены";
    let unmarked = "коричное яблоко";
    for phrase in [first, second, third, low, other, unmarked] {
        let response = call(
            &app,
            "POST",
            &format!("{demand}/keywords"),
            c,
            Some(json!({"value":phrase})),
            None,
        )
        .await;
        assert_eq!(response.status, StatusCode::OK, "{:?}", response.body);
    }
    let intent = |data: Value| {
        data["intents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["intent"] == "transactional")
            .unwrap()
            .clone()
    };
    let create = |intent: &str, phrase_keys: &[&str]| {
        let body = json!({"intent":intent,"phrase_keys":phrase_keys});
        call(&app, "POST", &groups, c, Some(body), None)
    };
    let keys = |data: &Value| {
        data.as_array()
            .unwrap()
            .iter()
            .map(|p| p["key"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let initial = intent(read().await.body);
    assert_eq!(initial["unavailable"], "needs_relevance");
    assert_eq!(initial["groups"], json!([]));
    assert_eq!(
        create("transactional", &[first]).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        create("transactional", &[]).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    for (phrase, relevance) in [
        (first, "high"),
        (second, "high"),
        (third, "medium"),
        (low, "low"),
        (other, "high"),
        (unmarked, "high"),
    ] {
        let mark = call(
            &app,
            "PUT",
            &format!("{comparison}/phrase"),
            c,
            Some(json!({"key":phrase,"relevance":relevance})),
            None,
        )
        .await;
        assert_eq!(mark.status, StatusCode::OK, "{:?}", mark.body);
    }
    for (phrase, vol, clicks, budget) in [(first, "100", "10", "50"), (third, "200", "20", "100")] {
        for (metric, value) in [
            ("vol", vol),
            ("forecast_clicks", clicks),
            ("forecast_budget", budget),
        ] {
            let saved = call(
                &app,
                "PUT",
                &format!("{demand}/metric"),
                c,
                Some(json!({"key":phrase,"metric":metric,"value":value})),
                None,
            )
            .await;
            assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
        }
    }
    let today = chrono::Utc::now().date_naive();
    let observation = |phrase: &str, count| {
        json!({"key":phrase,"observation":{
            "source":"wordstat","phrase_key":phrase,"count":count,"region":"Москва",
            "period_start":today - chrono::Duration::days(30),"period_end":today,"query_type":"точный","received_on":today
        }})
    };
    let legacy = call(
        &app,
        "PUT",
        &format!("{demand}/metric"),
        c,
        Some(json!({"key":first,"metric":"query_count","value":"77"})),
        None,
    )
    .await;
    assert_eq!(legacy.status, StatusCode::OK);
    for (phrase, count) in [(first, 500), (second, 10)] {
        let response = call(
            &app,
            "PUT",
            &format!("{demand}/wordstat"),
            c,
            Some(observation(phrase, count)),
            None,
        )
        .await;
        assert_eq!(response.status, StatusCode::OK, "{:?}", response.body);
    }
    let demand_rows = get(&demand).await.body;
    let first_demand = demand_rows["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["key"] == first)
        .unwrap();
    assert_eq!(first_demand["values"][1], "77");
    assert_eq!(first_demand["frequency"]["band"], "high");
    assert_eq!(first_demand["frequency"]["observation"]["count"], 500);
    let intent_before = intent(read().await.body);
    assert_eq!(
        intent_before["candidates"][0]["frequency"],
        first_demand["frequency"]
    );
    assert!(intent_before["candidates"][2]["frequency"].is_null());
    let before_comparison = get(&comparison).await.body;
    let before_demand = get(&demand).await.body;
    assert_eq!(
        keys(&intent(read().await.body)["candidates"]),
        [first, second, third]
    );
    for phrase in [low, other, unmarked] {
        assert_eq!(
            create("transactional", &[phrase]).await.status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    // Saving a prefilled draft keeps only the phrases checked in the editor.
    let saved = create("transactional", &[first, second]).await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    let row = &intent(saved.body)["groups"][0];
    let id = row["id"].as_str().unwrap();
    let update_url = format!("{groups}/{id}");
    let reopened = intent(read().await.body);
    assert_eq!(keys(&reopened["groups"][0]["phrases"]), [first, second]);
    assert_eq!(keys(&reopened["candidates"]), [third]);
    assert_eq!(
        create("transactional", &[first]).await.status,
        StatusCode::CONFLICT
    );

    let update = |version: &Value, phrase_keys: &[&str]| {
        let body = json!({"version":version,"phrase_keys":phrase_keys});
        call(&app, "PUT", &update_url, c, Some(body), None)
    };
    let updated = update(&row["version"], &[first]).await;
    assert_eq!(updated.status, StatusCode::OK, "{:?}", updated.body);
    assert_eq!(keys(&intent(updated.body)["groups"][0]["phrases"]), [first]);
    assert_eq!(
        update(&row["version"], &[first, second]).await.status,
        StatusCode::CONFLICT
    );
    let (a, b) = tokio::join!(
        create("transactional", &[third]),
        create("transactional", &[third])
    );
    assert_eq!(a.status.as_u16().min(b.status.as_u16()), 200);
    assert_eq!(a.status.as_u16().max(b.status.as_u16()), 409);
    assert_eq!(
        intent(read().await.body)["groups"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let latest = intent(read().await.body);
    let source = latest["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| keys(&g["phrases"]) == [first])
        .unwrap();
    let destination = latest["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| keys(&g["phrases"]) == [third])
        .unwrap();
    let move_url = format!("{groups}/{}", destination["id"].as_str().unwrap());
    let move_body = json!({"version":destination["version"],"phrase_keys":[third,first],
        "moves":[{"group":source["id"],"version":source["version"],"phrase_keys":[first]}]});
    let moved = call(&app, "PUT", &move_url, c, Some(move_body.clone()), None).await;
    assert_eq!(moved.status, StatusCode::OK, "{:?}", moved.body);
    assert_eq!(moved.body["forecast"]["forecast"]["budget"], 150.0);
    assert_eq!(moved.body["forecast"]["forecast"]["clicks"], 30.0);
    let moved = intent(moved.body);
    let source_now = moved["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["id"] == source["id"])
        .unwrap();
    assert_eq!(source_now["phrases"], json!([]));
    let empty_launch = format!(
        "{root}/implementation/company-launch/search/{}",
        source["id"].as_str().unwrap()
    );
    assert_eq!(get(&empty_launch).await.status, StatusCode::NOT_FOUND);

    let dest_now = moved["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["id"] == destination["id"])
        .unwrap();
    assert_eq!(keys(&dest_now["phrases"]), [third, first]);
    assert_eq!(dest_now["forecast"]["forecast"]["budget"], 150.0);
    assert_eq!(dest_now["forecast"]["forecast"]["clicks"], 30.0);
    assert_eq!(
        dest_now["phrases"][1]["frequency"]["observation"]["count"],
        500
    );
    assert_eq!(
        call(&app, "PUT", &move_url, c, Some(move_body), None)
            .await
            .status,
        StatusCode::CONFLICT
    );
    assert_eq!(get(&comparison).await.body, before_comparison);
    assert_eq!(get(&demand).await.body, before_demand);

    let other_project = new_project(&app, &cookie).await;
    let other_workspace = format!("/api/projects/{other_project}/implementation/company-search");
    assert_eq!(get(&other_workspace).await.body["intents"], json!([]));
    let denied = call(
        &app,
        "PUT",
        &format!("{other_workspace}/groups/{id}"),
        c,
        Some(json!({"version":2,"phrase_keys":[first]})),
        None,
    )
    .await;
    assert_eq!(denied.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Сравнение проектов · Компания».
#[sqlx::test(migrations = "../../db/migrations")]
async fn company_comparison_search(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let demand = format!("/api/projects/{project}/company-demand");
    let base = format!("/api/projects/{project}/company-comparison");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(r.body["total"], 0);
    assert_eq!(r.body["phrases"].as_array().unwrap().len(), 0);

    for v in ["купить пиццу", "доставка пиццы"] {
        let r = call(
            &app,
            "POST",
            &format!("{demand}/keywords"),
            c,
            Some(json!({"value": v})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(
        &app,
        "PUT",
        &format!("{demand}/metric"),
        c,
        Some(json!({"key": "купить пиццу", "metric": "query_count", "value": "1 200"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["phrases"][0]["frequency"], 1200.0);
    assert_eq!(r.body["phrases"][1]["frequency"], Value::Null);

    // Adding needs a valid domain, a name, a title and a type.
    let competitors_uri = format!("{base}/competitors");
    let add = |body: Value| call(&app, "POST", &competitors_uri, c, Some(body), None);
    let r = add(json!({"key": "купить пиццу", "domain": "123"})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        r.body["error"]["message"],
        "Введите корректный домен или адрес сайта"
    );
    let r = add(json!({"key": "купить пиццу", "domain": "pizza.ru", "title": "Пицца"})).await;
    assert_eq!(r.body["error"]["message"], "Введите название конкурента");
    let r = add(json!({"key": "купить пиццу", "domain": "pizza.ru", "name": "Пицца"})).await;
    assert_eq!(r.body["error"]["message"], "Введите заголовок из выдачи");
    let r = add(
        json!({"key": "купить пиццу", "domain": "pizza.ru", "name": "Пицца", "title": "Пицца"}),
    )
    .await;
    assert_eq!(r.body["error"]["message"], "Выберите тип конкурента");
    let r = add(json!({"key": "нет такого", "domain": "pizza.ru"})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    let r = add(
        json!({"key": "купить пиццу", "domain": "https://www.Pizza.ru/menu", "name": "Пицца Мир",
        "title": "Пицца с доставкой", "kind": "close"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["outcome"], "added");
    let pizza = r.body["competitor_id"].as_str().unwrap().to_string();
    let cmp = &r.body["comparison"];
    assert_eq!(cmp["competitors"][0]["site_domain"], "pizza.ru");
    assert_eq!(cmp["competitors"][0]["found"], json!(["купить пиццу"]));
    assert_eq!(cmp["phrases"][0]["counts"]["close"], 1);
    assert_eq!(
        (
            cmp["status"].as_str(),
            cmp["filled"].as_u64(),
            cmp["total"].as_u64()
        ),
        (Some("ready"), Some(1), Some(1))
    );

    // The same domain only marks the competitor for the phrase.
    let r = add(json!({"key": "доставка пиццы", "domain": "pizza.ru"})).await;
    assert_eq!(r.body["outcome"], "marked");
    assert_eq!(
        r.body["comparison"]["competitors"][0]["found"],
        json!(["купить пиццу", "доставка пиццы"])
    );
    let r = add(json!({"key": "доставка пиццы", "domain": "PIZZA.ru"})).await;
    assert_eq!(r.body["outcome"], "already");

    // A far competitor without a search result text leaves the block in progress.
    let r = add(json!({"key": "купить пиццу", "domain": "sushi.ru", "name": "Суши", "title": "x", "kind": "far"})).await;
    let sushi = r.body["competitor_id"].as_str().unwrap().to_string();
    let sushi_uri = format!("{base}/competitors/{sushi}");
    let patch_sushi = |body: Value| call(&app, "PATCH", &sushi_uri, c, Some(body), None);
    let r = patch_sushi(json!({"field": "serp_title", "value": " "})).await;
    assert_eq!(
        (
            r.body["status"].as_str(),
            r.body["filled"].as_u64(),
            r.body["total"].as_u64()
        ),
        (Some("in_progress"), Some(1), Some(2))
    );
    let r = patch_sushi(json!({"kind": "neighbor"})).await;
    assert_eq!(
        (r.body["status"].as_str(), r.body["total"].as_u64()),
        (Some("ready"), Some(1))
    );
    let r = patch_sushi(json!({"field": "domain", "value": "abc"})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        r.body["error"]["message"],
        "Введите домен или URL сайта либо магазина."
    );
    let r = patch_sushi(json!({"field": "strengths", "value": "Быстро"})).await;
    assert_eq!(r.body["competitors"][1]["strengths"], "Быстро");

    // Finish selects a phrase some competitor was found by; marking again un-finishes it.
    let r = call(
        &app,
        "POST",
        &format!("{base}/finish"),
        c,
        Some(json!({"key": "купить пиццу"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        (
            r.body["phrases"][0]["finished"].as_bool(),
            r.body["phrases"][0]["selected"].as_bool()
        ),
        (Some(true), Some(true))
    );
    assert_eq!(r.body["phrases"][0]["processed"], false);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/phrase"),
        c,
        Some(json!({"key": "купить пиццу", "relevance": "high"})),
        None,
    )
    .await;
    assert_eq!(r.body["phrases"][0]["processed"], true);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/found"),
        c,
        Some(json!({"competitor_id": sushi, "key": "купить пиццу", "found": false})),
        None,
    )
    .await;
    assert_eq!(r.body["phrases"][0]["finished"], false);
    assert_eq!(r.body["phrases"][0]["relevance"], "high");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/phrase"),
        c,
        Some(json!({"key": "купить пиццу", "relevance": "", "selected": false})),
        None,
    )
    .await;
    assert_eq!(
        (
            r.body["phrases"][0]["relevance"].clone(),
            r.body["phrases"][0]["selected"].clone()
        ),
        (Value::Null, json!(false))
    );

    // Sushi now has no phrases but a domain → hidden; it returns with a phrase.
    assert_eq!(r.body["competitors"].as_array().unwrap().len(), 1);
    // Removing «купить пиццу» from the list keeps pizza (still found by «доставка пиццы»).
    let r = call(
        &app,
        "POST",
        &format!("{demand}/keywords/remove"),
        c,
        Some(json!({"key": "доставка пиццы"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["competitors"][0]["found"], json!(["купить пиццу"]));

    // «Удалить» hides it.
    let r = call(
        &app,
        "POST",
        &format!("{base}/competitors/{pizza}/remove"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["competitors"].as_array().unwrap().len(), 0);
    assert_eq!(r.body["status"], "not_started");

    // Another user sees nothing.
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Целевая аудитория · Компания».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn target_audience_portraits(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/target-audience");
    let segments = format!("{base}/segments");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        (r.body["status"].clone(), r.body["total"].clone()),
        (json!("not_started"), json!(0))
    );

    // A company segment with name, demographics and geography, and an offer for it.
    let seg = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/segments"),
        c,
        Some(json!({})),
        None,
    )
    .await;
    let seg_id = seg.body["id"].as_str().unwrap().to_string();
    let seg_uri = format!("/api/projects/{project}/segments/{seg_id}");
    let r = call(
        &app,
        "PATCH",
        &seg_uri,
        c,
        Some(json!({"name": "Частные", "demographics": "женщины 25–40", "geography": "Москва"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["sources"][0]["name"], "Частные");
    assert_eq!(r.body["sources"][0]["portrait_id"], Value::Null);

    // «+ Частные» creates a linked portrait; a second link to it is refused.
    let r = call(
        &app,
        "POST",
        &segments,
        c,
        Some(json!({"company_segment_id": seg_id})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let p = &r.body["segments"][0];
    let pid = p["id"].as_str().unwrap().to_string();
    assert_eq!(
        (p["name"].clone(), p["who"].clone(), p["geography"].clone()),
        (json!("Частные"), json!("женщины 25–40"), json!("Москва"))
    );
    assert_eq!(p["offer"], Value::Null);
    assert_eq!(p["value_editable"], false);
    assert_eq!(r.body["sources"][0]["portrait_id"], json!(pid));
    assert_eq!(
        (r.body["filled"].clone(), r.body["total"].clone()),
        (json!(1), json!(6))
    );
    let r = call(
        &app,
        "POST",
        &segments,
        c,
        Some(json!({"company_segment_id": seg_id})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Plain fields; a cleared name stays empty (hand-edited).
    let uri = format!("{segments}/{pid}");
    for (field, value) in [
        ("jtbd", "подарок\nподарок; сюрприз"),
        ("problem", "нет времени"),
        ("criteria", "цена"),
        ("objections", "сроки"),
    ] {
        let r = call(
            &app,
            "PATCH",
            &uri,
            c,
            Some(json!({"field": field, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(
        &app,
        "PATCH",
        &uri,
        c,
        Some(json!({"field": "name", "value": ""})),
        None,
    )
    .await;
    assert_eq!(r.body["segments"][0]["name"], "");
    assert_eq!(r.body["filled"], 4);
    let r = call(
        &app,
        "PATCH",
        &uri,
        c,
        Some(json!({"field": "name", "value": "Мамы"})),
        None,
    )
    .await;
    assert_eq!(r.body["status"], "in_progress");

    // An offer for the segment owns «Оффер»; editing it in place is refused, approval versions it.
    let offers = format!("/api/projects/{project}/offers");
    let offer_id = call(&app, "POST", &offers, c, None, None).await.body["id"]
        .as_str()
        .unwrap()
        .to_string();
    let r = call(
        &app,
        "PATCH",
        &format!("{offers}/{offer_id}"),
        c,
        Some(json!({"segment_id": seg_id, "rational": "доставка", "unified": "Гарантия", "cta_primary": "Купить"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let p = &r.body["segments"][0];
    assert_eq!(
        (p["value"].clone(), r.body["status"].clone()),
        (json!("Гарантия"), json!("ready"))
    );
    assert_eq!(p["offer"]["rational"], "доставка");
    assert_eq!(p["offer"]["history"].as_array().unwrap().len(), 2);
    let r = call(
        &app,
        "PATCH",
        &uri,
        c,
        Some(json!({"field": "value", "value": "своё"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    let approve = format!("{uri}/approve");
    let r = call(
        &app,
        "POST",
        &approve,
        c,
        Some(json!({"field": "unified", "value": "  "})),
        None,
    )
    .await;
    assert_eq!(r.body["error"]["message"], "Введите оффер.");
    let r = call(
        &app,
        "POST",
        &approve,
        c,
        Some(json!({"field": "unified", "value": "Вернём деньги"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let offer = &r.body["segments"][0]["offer"];
    assert_eq!(offer["unified"], "Вернём деньги");
    let last = offer["history"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(
        (
            last["origin"].clone(),
            last["reason"].clone(),
            last["jtbd"].clone(),
            last["rational"].clone()
        ),
        (
            json!("gate1-target-audience"),
            json!("Уточнено в Целевой аудитории"),
            json!("подарок\nподарок; сюрприз"),
            json!("доставка")
        )
    );
    let r = call(
        &app,
        "POST",
        &approve,
        c,
        Some(json!({"field": "cta_secondary", "value": "Узнать", "reason": "тест"})),
        None,
    )
    .await;
    let offer = &r.body["segments"][0]["offer"];
    assert_eq!(offer["cta_secondary"], "Узнать");
    assert_eq!(offer["history"].as_array().unwrap().len(), 4);
    // Unchanged text: no version.
    let r = call(
        &app,
        "POST",
        &approve,
        c,
        Some(json!({"field": "cta_secondary", "value": "Узнать"})),
        None,
    )
    .await;
    assert_eq!(
        r.body["segments"][0]["offer"]["history"]
            .as_array()
            .unwrap()
            .len(),
        4
    );

    // Duplicate goes right after the original, unlinked, with every value copied.
    call(&app, "POST", &segments, c, Some(json!({})), None).await;
    let r = call(&app, "POST", &format!("{uri}/duplicate"), c, None, None).await;
    let list = r.body["segments"].as_array().unwrap();
    assert_eq!(list.len(), 3);
    assert_eq!(
        (
            list[1]["name"].clone(),
            list[1]["value"].clone(),
            list[1]["linked"].clone()
        ),
        (json!("Мамы - копия"), json!("Вернём деньги"), json!(false))
    );
    assert_eq!(list[1]["value_editable"], true);
    assert_eq!(list[2]["name"], "");

    // Link the copy to the taken segment: refused; unlink the original, then it works.
    let copy = list[1]["id"].as_str().unwrap().to_string();
    let link = |id: &str| format!("{segments}/{id}/link");
    let r = call(
        &app,
        "PUT",
        &link(&copy),
        c,
        Some(json!({"company_segment_id": seg_id})),
        None,
    )
    .await;
    assert_eq!(
        r.body["error"]["message"],
        "Этот сегмент компании уже связан с другим портретом."
    );
    call(
        &app,
        "PUT",
        &link(&pid),
        c,
        Some(json!({"company_segment_id": null})),
        None,
    )
    .await;
    let r = call(
        &app,
        "PUT",
        &link(&copy),
        c,
        Some(json!({"company_segment_id": seg_id})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["sources"][0]["portrait_id"], json!(copy));

    // An archived company segment: the portrait is no longer linked.
    call(&app, "POST", &format!("{seg_uri}/archive"), c, None, None).await;
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["segments"][1]["linked"], false);
    assert_eq!(r.body["sources"], json!([]));

    let r = call(
        &app,
        "POST",
        &format!("{segments}/{copy}/remove"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["segments"].as_array().unwrap().len(), 2);
    let r = call(
        &app,
        "POST",
        &format!("{segments}/{copy}/remove"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_home(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/site-audit");
    let home = format!("{base}/cards/home");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["cards"].as_array().unwrap().len(), 18);
    assert_eq!(
        (
            r.body["ready"].clone(),
            r.body["included"].clone(),
            r.body["status"].clone()
        ),
        // «Пользовательское соглашение» is not counted until Gate 0 requires the rules on a page.
        (json!(0), json!(17), json!("in_progress"))
    );
    assert_eq!(r.body["home"]["page_needed"], "needed");
    assert_eq!(r.body["home"]["page_status"], "not_started");

    // Two categories with a position each; the description is generated from the positions.
    let mut ids = Vec::new();
    for name in ["Пицца", "Роллы"] {
        let r = call(
            &app,
            "POST",
            &format!("{p}/categories"),
            c,
            Some(json!({"name": name})),
            None,
        )
        .await;
        ids.push(r.body["id"].as_str().unwrap().to_owned());
    }
    let r = call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(json!({"name": "Маргарита", "primary_category_id": ids[0]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let cats = &r.body["home"]["categories"];
    assert_eq!(cats[0]["name"], "Пицца");
    assert_eq!(
        cats[0]["description"],
        "В категории представлены Маргарита."
    );
    assert_eq!(cats[0]["cta"], "Смотреть все");
    assert_eq!(cats[1]["description"], "");
    let segments = |b: &Value| b["home"]["sections"][1]["status"].clone();
    assert_eq!(segments(&r.body), json!("in_progress"));

    // ↓ moves «Пицца» after «Роллы»; at the edge nothing moves.
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories/{}/move", ids[0]),
        c,
        Some(json!({"direction": "down"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["home"]["categories"][0]["name"], "Роллы");
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories/{}/move", ids[0]),
        c,
        Some(json!({"direction": "down"})),
        None,
    )
    .await;
    assert_eq!(r.body["home"]["categories"][1]["name"], "Пицца");
    let missing = "00000000-0000-0000-0000-000000000000";
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories/{missing}/move"),
        c,
        Some(json!({"direction": "up"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // A hand-written description, an emptied CTA (shared with the hub) and a photo link.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/categories/{}/description", ids[1]),
        c,
        Some(json!({"value": ""})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/cards/catalog-hub/fields"),
        c,
        Some(json!({"key": format!("cta:{}", ids[0]), "value": "Заказать"})),
        None,
    )
    .await;
    assert_eq!(r.body["home"]["categories"][1]["cta"], "Заказать");
    let r = call(
        &app,
        "PATCH",
        &format!("{home}/fields"),
        c,
        Some(json!({"key": format!("segment_image:{}", ids[0]), "value": "https://a.ru/p.jpg"})),
        None,
    )
    .await;
    assert_eq!(
        r.body["home"]["categories"][1]["image"],
        "https://a.ru/p.jpg"
    );

    // Fields: unknown keys and over-long texts are refused.
    for (key, value) in [("nope", "x".to_owned()), ("h1", "я".repeat(2001))] {
        let r = call(
            &app,
            "PATCH",
            &format!("{home}/fields"),
            c,
            Some(json!({"key": key, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{key}");
    }
    let r = call(
        &app,
        "PATCH",
        &format!("{home}/fields"),
        c,
        Some(json!({"key": "h1", "value": "Пицца за 30 минут"})),
        None,
    )
    .await;
    assert_eq!(r.body["home"]["fields"]["h1"], "Пицца за 30 минут");
    // No website: the page is not started whatever is filled.
    assert_eq!(r.body["home"]["page_status"], "not_started");
    let r = call(
        &app,
        "PUT",
        &format!("{p}/profile"),
        c,
        Some(json!({"website": "pizza.ru"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["home"]["url"], "https://pizza.ru");
    assert_eq!(r.body["home"]["page_status"], "in_progress");
    assert_eq!(r.body["cards"][0]["status"], "in_progress");
    assert_eq!(r.body["status"], "in_progress");

    // Cases: add, fill, remove.
    let r = call(&app, "POST", &format!("{home}/cases"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let case_id = r.body["home"]["cases"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("{home}/cases/{case_id}"),
        c,
        Some(json!({"field": "result", "value": "+30% заказов"})),
        None,
    )
    .await;
    assert_eq!(r.body["home"]["cases"][0]["result"], "+30% заказов");
    assert_eq!(r.body["home"]["sections"][3]["status"], "in_progress");
    let r = call(
        &app,
        "POST",
        &format!("{home}/cases/{case_id}/remove"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["home"]["cases"], json!([]));
    let r = call(
        &app,
        "POST",
        &format!("{base}/cards/about/cases"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Usage and decisions: «Не учитывать» excludes the card, «Реализовано» makes it ready.
    let r = call(
        &app,
        "PUT",
        &format!("{home}/page-needed"),
        c,
        Some(json!({"page_needed": "undecided"})),
        None,
    )
    .await;
    assert_eq!(r.body["home"]["page_status"], "in_progress");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/cards/about/decision"),
        c,
        Some(json!({"decision": "excluded"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        (r.body["included"].clone(), r.body["excluded"].clone()),
        (json!(16), json!(2))
    );
    assert_eq!(r.body["cards"][4]["status"], "not_required");
    let r = call(
        &app,
        "PUT",
        &format!("{home}/decision"),
        c,
        Some(json!({"decision": "implemented"})),
        None,
    )
    .await;
    assert_eq!(
        (
            r.body["ready"].clone(),
            r.body["cards"][0]["decision"].clone()
        ),
        (json!(1), json!("implemented"))
    );
    let r = call(
        &app,
        "PUT",
        &format!("{home}/decision"),
        c,
        Some(json!({"decision": null})),
        None,
    )
    .await;
    assert_eq!(r.body["cards"][0]["decision"], Value::Null);

    // Another user's project is not found.
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &format!("{home}/decision"),
        Some(other.as_str()),
        Some(json!({"decision": null})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// «Импорт CSV / XLS / XLSX с метриками»: an XLSX body comes back as the first sheet's rows.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn spreadsheet_rows_reads_xlsx(pool: PgPool) {
    let app = app(pool, true);
    let mut book = rust_xlsxwriter::Workbook::new();
    let sheet = book.add_worksheet();
    sheet.write_string(0, 0, "Ключевая фраза").unwrap();
    sheet.write_string(0, 1, "Показы в месяц").unwrap();
    sheet.write_string(1, 0, "купить диван").unwrap();
    sheet.write_number(1, 1, 1200.0).unwrap();
    let bytes = book.save_to_buffer().unwrap();
    let post = |cookie: Option<String>, body: Vec<u8>| {
        let mut req = Request::builder()
            .method("POST")
            .uri("/api/spreadsheet/rows")
            .header(header::CONTENT_TYPE, "application/octet-stream");
        if let Some(c) = cookie {
            req = req.header(header::COOKIE, c);
        }
        app.clone().oneshot(req.body(Body::from(body)).unwrap())
    };

    let anonymous = post(None, bytes.clone()).await.unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);

    let cookie = register(&app, "sheet@example.com").await;
    let res = post(Some(cookie.clone()), bytes).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(
        body,
        json!({
            "rows": [["Ключевая фраза", "Показы в месяц"], ["купить диван", "1200"]],
            "sheets": [{"name": "Sheet1", "rows": [["Ключевая фраза", "Показы в месяц"], ["купить диван", "1200"]]}],
        })
    );

    let bad = post(Some(cookie), b"phrase,vol\n".to_vec()).await.unwrap();
    assert_eq!(bad.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_hub(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/site-audit");
    let hub = format!("{base}/cards/catalog-hub");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let h = &r.body["hub"];
    assert_eq!(h["name"], "Каталог (Хаб)");
    // The empty «Пагинация + перелинковка» is «Не нужна», so the hub is already in progress (as on live).
    assert_eq!(h["sections"][4]["status"], "not_required");
    assert_eq!(h["page_status"], "in_progress");
    assert_eq!(r.body["cards"][1]["status"], "in_progress");
    assert_eq!(h["sources"][0]["key"], "fixed:catalog");

    // A category with a URL in «Платформа» becomes a suggested page.
    let cat = call(
        &app,
        "POST",
        &format!("{p}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let cat_id = cat.body["id"].as_str().unwrap().to_owned();
    let platform = json!({"fixed": {"catalog": "https://a.ru/catalog/"}, "categories": {cat_id.clone(): "https://a.ru/pizza"}});
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": platform, "infra": [], "channels": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let h = &r.body["hub"];
    let key = format!("categories:{cat_id}");
    assert_eq!(h["url"], "https://a.ru/catalog/");
    assert_eq!(h["suggestions"], json!([key]));
    assert_eq!(h["sources"][0]["path"], "/pizza");
    // URL, default CTA and a generated-empty description: the showcase is in progress.
    assert_eq!(h["sections"][1]["status"], "in_progress");

    // Links: unknown pages and the hub itself are refused; a chosen page is listed.
    for links in [
        json!(["fixed:nope"]),
        json!(["fixed:catalog"]),
        json!([key, key]),
    ] {
        let r = call(
            &app,
            "PUT",
            &format!("{hub}/links"),
            c,
            Some(json!({"links": links})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{links}");
    }
    let r = call(
        &app,
        "PUT",
        &format!("{hub}/links"),
        c,
        Some(json!({"links": [key, "fixed:about"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let h = &r.body["hub"];
    assert_eq!(h["links"][0]["name"], "Пицца");
    assert_eq!(h["links"][1]["path"], "");
    assert_eq!(h["sections"][4]["status"], "in_progress");
    assert_eq!(h["suggestions"], json!([]));
    // «Подтвердить готовность» needs a URL for every chosen page.
    let r = call(&app, "POST", &format!("{hub}/links/approve"), c, None, None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &format!("{hub}/links"),
        c,
        Some(json!({"links": [key]})),
        None,
    )
    .await;
    assert_eq!(r.body["hub"]["links_approved"], false);
    let r = call(&app, "POST", &format!("{hub}/links/approve"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["hub"]["links_approved"], true);
    assert_eq!(r.body["hub"]["sections"][4]["status"], "ready");
    // Another selection drops the confirmation.
    let r = call(
        &app,
        "PUT",
        &format!("{hub}/links"),
        c,
        Some(json!({"links": [key, "fixed:home"]})),
        None,
    )
    .await;
    assert_eq!(r.body["hub"]["links_approved"], false);

    // Fields: «Есть отзывы/кейсы» takes Да / Нет / Не указано only.
    let r = call(
        &app,
        "PATCH",
        &format!("{hub}/fields"),
        c,
        Some(json!({"key": "trust_has_reviews", "value": "maybe"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PATCH",
        &format!("{hub}/fields"),
        c,
        Some(json!({"key": "trust_has_reviews", "value": "no"})),
        None,
    )
    .await;
    assert_eq!(r.body["hub"]["sections"][3]["status"], "not_required");
    let r = call(
        &app,
        "PATCH",
        &format!("{hub}/fields"),
        c,
        Some(json!({"key": format!("image:{cat_id}"), "value": "https://a.ru/p.jpg"})),
        None,
    )
    .await;
    assert_eq!(
        r.body["hub"]["categories"][0]["image"],
        "https://a.ru/p.jpg"
    );
    assert_eq!(r.body["home"]["categories"][0]["image"], "");
    let r = call(
        &app,
        "PATCH",
        &format!("{hub}/fields"),
        c,
        Some(json!({"key":"h1","value":"Каталог"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "PUT",
        &format!("{hub}/decision"),
        c,
        Some(json!({"decision":"implemented"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "GET",
        &format!("{p}/traffic-readiness/page-content/catalog"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let fields = r.body["fields"].as_array().unwrap();
    assert_eq!(
        fields.iter().find(|f| f["key"] == "h1").unwrap()["expected"],
        "Каталог"
    );
    assert!(!fields.iter().any(|f| f["key"] == "price"));
    let r = call(
        &app,
        "PUT",
        &format!("{hub}/decision"),
        c,
        Some(json!({"decision":null})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "PUT",
        &format!("{hub}/page-needed"),
        c,
        Some(json!({"page_needed": "not_needed"})),
        None,
    )
    .await;
    assert_eq!(r.body["cards"][1]["status"], "not_required");
    assert_eq!(r.body["excluded"], 2);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/cards/about/links"),
        c,
        Some(json!({"links": []})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

/// A file cell with a NUL character (Postgres text cannot hold one) is imported without it, not a 500.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_demand_import_drops_nul_characters(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "nul@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/company-demand");
    let r = call(
        &app,
        "POST",
        &format!("{base}/keywords"),
        c,
        Some(json!({"value": "купить пиццу"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let rows = json!([
        ["Ключевая\u{0}фраза", "Показы в месяц"],
        ["купить пиццу\u{0}", "1\u{0}20"],
        ["н\u{0}ет такой", "5"],
    ]);
    let r = call(
        &app,
        "POST",
        &format!("{base}/import"),
        c,
        Some(json!({"file_name": "f\u{0}.xls", "rows": rows})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["rows"][0]["values"][0], "120");
    assert_eq!(r.body["last_import"]["unmatched"][0]["phrase"], "нет такой");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_categories(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/site-audit");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["categories"]["pages"], json!([]));
    assert_eq!(r.body["cards"][2]["status"], "not_started");

    let mut ids = Vec::new();
    for name in ["Пицца", "Роллы"] {
        let r = call(
            &app,
            "POST",
            &format!("{p}/categories"),
            c,
            Some(json!({"name": name})),
            None,
        )
        .await;
        ids.push(r.body["id"].as_str().unwrap().to_owned());
    }
    let mut products = Vec::new();
    for name in ["Маргарита", "Пепперони"] {
        let r = call(
            &app,
            "POST",
            &format!("{p}/products"),
            c,
            Some(json!({"name": name, "primary_category_id": ids[0], "additional_category_ids": [ids[1]]})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
        products.push(r.body["id"].as_str().unwrap().to_owned());
    }
    let platform = json!({"categories": {ids[0].clone(): "/pizza", ids[1].clone(): "/rolls"},
        "products": {products[0].clone(): "/margarita"}});
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": platform, "infra": [], "channels": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    // One page per category; a needed page is «В работе» («Позвонить» counts, as on live).
    let r = call(&app, "GET", &base, c, None, None).await;
    let page = &r.body["categories"]["pages"][0];
    assert_eq!(page["id"], ids[0].as_str());
    assert_eq!(page["name"], "Пицца");
    assert_eq!(page["url"], "/pizza");
    assert_eq!(page["lead_call"], "Позвонить");
    assert_eq!(page["page_status"], "in_progress");
    assert_eq!(page["products"][0]["name"], "Маргарита");
    assert_eq!(page["products"][1]["url_issue"], "missing");
    assert_eq!(page["sections"][1]["status"], "in_progress");
    // The other category is linked automatically; it links back.
    assert_eq!(page["links"][0]["key"], format!("categories:{}", ids[1]));
    assert_eq!(page["incoming"], json!(["Роллы"]));
    assert_eq!(page["sections"][4]["status"], "ready");
    // Product-level CTA picker: only this product's offers.
    assert_eq!(page["products"][0]["cta_choices"], json!([]));
    let r = call(
        &app,
        "POST",
        &format!("{p}/products/{}/offers", products[0]),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let offer = format!("{p}/product-offers/{}", r.body["id"].as_str().unwrap());
    let r = call(
        &app,
        "PATCH",
        &offer,
        c,
        Some(json!({"unified": "Тонкое тесто", "cta_primary": "Заказать пиццу", "cta_alternative": "заказать  ПИЦЦУ"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let pizza = &r.body["categories"]["pages"][0];
    assert_eq!(
        pizza["products"][0]["cta_choices"],
        json!([{"role": "primary", "value": "Заказать пиццу"}])
    );
    assert_eq!(pizza["products"][1]["cta_choices"], json!([]));

    // Product order ↑ / ↓.
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories/{}/products/{}/move", ids[0], products[1]),
        c,
        Some(json!({"direction": "up"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["categories"]["pages"][0]["products"][0]["name"],
        "Пепперони"
    );

    // Card fields: the description fills the card; unknown keys are refused.
    let fields = format!("{base}/category-pages/{}/fields", ids[0]);
    let key = format!("product:{}:description", products[1]);
    let r = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": key, "value": "Острая"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["categories"]["pages"][0]["products"][0]["description"],
        "Острая"
    );
    let r = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "nope", "value": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Taking the related page out leaves no links: «Не нужна».
    let links = format!("{base}/category-pages/{}/links", ids[0]);
    let rolls = format!("categories:{}", ids[1]);
    let r = call(
        &app,
        "POST",
        &links,
        c,
        Some(json!({"key": rolls, "remove": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let page = &r.body["categories"]["pages"][0];
    assert_eq!(page["links"], json!([]));
    assert_eq!(page["sections"][4]["status"], "not_required");
    assert_eq!(page["choices"][0], rolls.as_str());
    let r = call(
        &app,
        "POST",
        &links,
        c,
        Some(json!({"key": "fixed:about", "remove": false})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "POST",
        &links,
        c,
        Some(json!({"key": rolls, "remove": false})),
        None,
    )
    .await;
    assert_eq!(
        r.body["categories"]["pages"][0]["links"][0]["key"],
        rolls.as_str()
    );

    // Pages added by hand: rename, remove; a category page keeps its name.
    let r = call(
        &app,
        "POST",
        &format!("{base}/category-pages"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let added = r.body["categories"]["pages"][2]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        r.body["categories"]["pages"][2]["sections"][4]["status"],
        "in_progress"
    );
    let r = call(
        &app,
        "PUT",
        &format!("{base}/category-pages/{added}/name"),
        c,
        Some(json!({"name": "Акции"})),
        None,
    )
    .await;
    assert_eq!(r.body["categories"]["pages"][2]["name"], "Акции");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/category-pages/{}/name", ids[0]),
        c,
        Some(json!({"name": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "POST",
        &format!("{base}/category-pages/{}/remove", ids[0]),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "POST",
        &format!("{base}/category-pages/{added}/remove",),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["categories"]["pages"].as_array().unwrap().len(), 2);

    // Every page not needed → the card is not required («Не учитывается»).
    for id in &ids {
        let r = call(
            &app,
            "PUT",
            &format!("{base}/category-pages/{id}/page-needed"),
            c,
            Some(json!({"page_needed": "not_needed"})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["categories"]["status"], "not_required");
    assert_eq!(r.body["cards"][2]["status"], "not_required");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/category-pages/00000000-0000-0000-0000-000000000000/page-needed"),
        c,
        Some(json!({"page_needed": "needed"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_blog(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    let blog = format!("{base}/cards/blog");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let b = &r.body["blog"];
    assert_eq!(b["page_status"], "not_started");
    assert_eq!(b["options"]["page_size"], 6);
    assert_eq!(b["sections"][1]["off"], true);
    assert_eq!(b["sections"][1]["status"], "ready");

    let r = call(
        &app,
        "PATCH",
        &format!("{blog}/fields"),
        c,
        Some(json!({"key": "h1", "value": "Блог"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["blog"]["page_status"], "in_progress");
    assert_eq!(r.body["blog"]["sections"][0]["status"], "in_progress");
    assert_eq!(r.body["cards"][3]["card"], "blog");
    assert_eq!(r.body["cards"][3]["status"], "in_progress");

    let r = call(
        &app,
        "PATCH",
        &format!("{blog}/fields"),
        c,
        Some(json!({"key": "opt_rubrics", "value": "yes"})),
        None,
    )
    .await;
    assert_eq!(r.body["blog"]["sections"][1]["status"], "not_started");
    for (key, value) in [("opt_page_size", "7"), ("opt_method", "x"), ("nope", "1")] {
        let r = call(
            &app,
            "PATCH",
            &format!("{blog}/fields"),
            c,
            Some(json!({"key": key, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{key}");
    }
    let r = call(
        &app,
        "PUT",
        &format!("{blog}/page-needed"),
        c,
        Some(json!({"page_needed": "not_needed"})),
        None,
    )
    .await;
    assert_eq!(r.body["cards"][3]["status"], "not_required");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_generic_pages(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    let about = format!("{base}/cards/about/fields");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let page = &r.body["pages"][0];
    assert_eq!(page["card"], "about");
    assert_eq!(page["sections"][0]["key"], "about_hero");
    assert_eq!(page["sections"][0]["fields"][0], "h1");
    assert_eq!(page["sections"][4]["key"], "seo");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/cards/about/page-needed"),
        c,
        Some(json!({"page_needed": "not_needed"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["pages"][0]["page_needed"], "not_needed");
    call(
        &app,
        "PUT",
        &format!("{base}/cards/about/page-needed"),
        c,
        Some(json!({"page_needed": "needed"})),
        None,
    )
    .await;

    let r = call(
        &app,
        "PATCH",
        &about,
        c,
        Some(json!({"key": "h1", "value": "Миссия"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["pages"][0]["sections"][0]["status"], "in_progress");
    // Without a URL in «Платформа» the page is not started (generic page status).
    assert_eq!(r.body["pages"][0]["page_status"], "not_started");

    // «Отсутствует» moves the text into the note; leaving it keeps the note as the text.
    let r = call(
        &app,
        "PATCH",
        &about,
        c,
        Some(json!({"key": "h1__flag", "value": "missing"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["pages"][0]["fields"]["h1__flagNote"], "Миссия");
    let r = call(
        &app,
        "PATCH",
        &about,
        c,
        Some(json!({"key": "h1__flagNote", "value": "План"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = call(
        &app,
        "PATCH",
        &about,
        c,
        Some(json!({"key": "h1__flag", "value": "works"})),
        None,
    )
    .await;
    assert_eq!(r.body["pages"][0]["fields"]["h1"], "План");
    for (key, value) in [("h1__flag", "x"), ("nope", "1")] {
        let r = call(
            &app,
            "PATCH",
            &about,
            c,
            Some(json!({"key": key, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{key}");
    }

    // «Thank you page» and «404» share the page model; they come last, in that order.
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/cards/thank-you/fields"),
        c,
        Some(json!({"key": "thankyou_goal", "value": "/thank-you"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let pages = r.body["pages"].as_array().unwrap();
    let n = pages.len();
    assert_eq!(pages[n - 2]["card"], "thank-you");
    assert_eq!(pages[n - 2]["sections"][0]["key"], "thankyou_confirm");
    assert_eq!(pages[n - 2]["sections"][0]["status"], "in_progress");
    assert_eq!(pages[n - 1]["card"], "not-found");
    assert_eq!(
        pages[n - 1]["sections"][0]["fields"][3],
        "notfound_top_links"
    );
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/cards/not-found/fields"),
        c,
        Some(json!({"key": "thankyou_goal", "value": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_legal_pages(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    let fields = format!("{base}/cards/contacts/fields");
    let contacts = |body: &Value| {
        body["pages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["card"] == "contacts")
            .cloned()
            .unwrap()
    };

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let page = contacts(&r.body);
    assert_eq!(page["sections"][0]["key"], "contacts_hero");
    assert_eq!(page["sections"][5]["key"], "final_cta");
    // Without Gate 0 answers the seller rule is unknown: «Нужно уточнить», exclusion locked.
    assert_eq!(page["legal"]["rules"][0]["page"], "company_details");
    assert_eq!(page["legal"]["rules"][0]["label"], "unknown");
    assert_eq!(page["legal"]["needs_review"], true);
    assert_eq!(page["legal"]["exclusion_locked"], true);
    let card = |body: &Value| {
        body["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["card"] == "contacts")
            .unwrap()["status"]
            .clone()
    };
    assert_eq!(card(&r.body), "in_progress");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/cards/contacts/decision"),
        c,
        Some(json!({"decision": "excluded"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    let r = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "contacts_map__mode", "value": "not_needed"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let page = contacts(&r.body);
    assert_eq!(page["sections"][2]["off"], true);
    assert_eq!(page["sections"][2]["status"], "ready");
    let r = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "cta_mode", "value": "not_needed"})),
        None,
    )
    .await;
    assert_eq!(contacts(&r.body)["sections"][5]["status"], "ready");
    for (key, value) in [("contacts_map__mode", "x"), ("about_team", "1")] {
        let r = call(
            &app,
            "PATCH",
            &fields,
            c,
            Some(json!({"key": key, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{key}");
    }
    let r = call(&app, "GET", &base, c, None, None).await;
    let page = |card: &str| {
        r.body["pages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["card"] == card)
            .cloned()
            .unwrap()
    };
    let keys = |p: &Value| {
        p["sections"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["key"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    // The site rules section stays out of the offer until the rules are placed there; no final CTA.
    assert_eq!(
        keys(&page("legal-offer")),
        [
            "offer_hero",
            "offer_seller",
            "offer_order",
            "offer_delivery",
            "page_heading",
            "seo"
        ]
    );
    assert_eq!(page("legal-offer")["legal"]["rules"][0]["page"], "offer");
    assert_eq!(keys(&page("privacy")).last().unwrap(), "final_cta");
    assert_eq!(
        page("data-consent")["legal"]["rules"][0]["page"],
        "data_consent"
    );
    assert_eq!(
        page("legal-returns")["sections"][1]["key"],
        "returns_conditions"
    );
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/cards/legal-returns/fields"),
        c,
        Some(json!({"key": "cta_mode", "value": "needed"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let consent = format!("{base}/cards/data-consent/fields");
    let r = call(
        &app,
        "PATCH",
        &consent,
        c,
        Some(json!({"key": "forms_cart_pdn", "value": "yes"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "PATCH",
        &consent,
        c,
        Some(json!({"key": "forms_cart_pdn", "value": "maybe"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    // «Пользовательское соглашение» without Gate 0 answers: not counted, the pill reads «Не известно».
    let r = call(&app, "GET", &base, c, None, None).await;
    let ua = r.body["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["card"] == "legal-user-agreement")
        .cloned()
        .unwrap();
    assert_eq!(ua["sections"][1]["key"], "user_agreement_access");
    assert_eq!(ua["legal"]["status_label"], "unknown");
    assert_eq!(ua["legal"]["needs_review"], false);
    assert_eq!(ua["legal"]["in_offer"], false);
    let status = r.body["cards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["card"] == "legal-user-agreement")
        .unwrap()["status"]
        .clone();
    assert_eq!(status, "not_required");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_cookie_banner(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    let fields = format!("{base}/cards/cookie/fields");
    let approve = format!("{base}/cookie/approve");
    let status = |body: &Value| {
        body["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["card"] == "cookie")
            .unwrap()["status"]
            .clone()
    };
    let set = |key: &'static str, value: &'static str| {
        let app = app.clone();
        let fields = fields.clone();
        let cookie = cookie.clone();
        async move {
            call(
                &app,
                "PATCH",
                &fields,
                Some(cookie.as_str()),
                Some(json!({"key": key, "value": value})),
                None,
            )
            .await
        }
    };

    // No Gate 0 answers: the rule is unknown, clarify the first answer; notice only by default.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let b = &r.body["cookie"];
    assert_eq!(b["message"]["kind"], "clarify");
    assert_eq!(b["message"]["question"], "processes_personal_data");
    assert_eq!(
        (b["mode"].as_str(), b["zone"].as_str()),
        (Some("notice_only"), Some("ru"))
    );
    assert_eq!(b["zone_auto"], true);
    assert_eq!(b["config"], Value::Null);
    assert_eq!(b["answers"].as_array().unwrap().len(), 1);
    assert_eq!(status(&r.body), "in_progress");

    // EU with accept only: a problem.
    assert_eq!(set("cookie_zone", "eu").await.status, StatusCode::OK);
    let r = set("cookie_mode", "accept").await;
    assert_eq!(r.body["cookie"]["message"]["kind"], "choose_reject");
    assert_eq!(status(&r.body), "problem");
    assert_eq!(
        set("cookie_mode", "x").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        set("cookie_approval", "x").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Automatic mode for EU: T972 with three actions needs an optional category.
    let r = set("cookie_mode", "").await;
    let b = &r.body["cookie"];
    assert_eq!(b["mode"], "accept_reject_settings");
    assert_eq!(b["message"]["kind"], "categories");
    assert_eq!(b["config"]["text"]["accept"], "Принять все");
    assert_eq!(
        call(&app, "POST", &approve, c, None, None).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let r = set("cookie_category_analytics", "yes").await;
    assert_eq!(r.body["cookie"]["message"]["kind"], "approve");

    // Agreed, then changed.
    let r = call(&app, "POST", &approve, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["cookie"]["approved"], true);
    assert_eq!(status(&r.body), "ready");
    let r = set("legal_cookie_banner_accept", "Согласен").await;
    assert_eq!(r.body["cookie"]["message"]["kind"], "changed");
    assert_eq!(status(&r.body), "in_progress");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_header(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    let fields = format!("{base}/cards/header/fields");
    let status = |body: &Value| {
        body["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["card"] == "header")
            .unwrap()["status"]
            .clone()
    };

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let entries = r.body["header"]["entries"].as_array().unwrap();
    let keys: Vec<&str> = entries.iter().map(|e| e["key"].as_str().unwrap()).collect();
    assert_eq!(
        keys,
        [
            "logo", "catalog", "on_order", "about", "blog", "delivery", "contacts"
        ]
    );
    assert_eq!(entries[1]["name"], "Каталог (Хаб)");
    assert_eq!(entries[0]["url"], "");
    assert_eq!(status(&r.body), "not_started");

    let profile = format!("/api/projects/{project}/profile");
    for (version, website) in ["https://site.test/", "https://updated.site.test"]
        .into_iter()
        .enumerate()
    {
        let saved = call(
            &app,
            "PUT",
            &profile,
            c,
            Some(json!({"website": website})),
            Some(&version.to_string()),
        )
        .await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
        let audit = call(&app, "GET", &base, c, None, None).await;
        assert_eq!(audit.status, StatusCode::OK, "{:?}", audit.body);
        assert_eq!(audit.body["home"]["url"], saved.body["website"]);
        assert_eq!(
            audit.body["header"]["entries"][0]["url"],
            saved.body["website"]
        );
        assert_eq!(audit.body["header"]["entries"][1]["url"], "");
        assert_eq!(status(&audit.body), "not_started");
    }

    let bad = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "check:logo", "value": "no"})),
        None,
    )
    .await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
    let bad = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "check:footer", "value": "yes"})),
        None,
    )
    .await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
    // Optional items do not count.
    for key in ["check:phone", "check:special"] {
        let r = call(
            &app,
            "PATCH",
            &fields,
            c,
            Some(json!({"key": key, "value": "yes"})),
            None,
        )
        .await;
        assert_eq!(status(&r.body), "not_started");
    }
    let mut last = Value::Null;
    for key in keys {
        let r = call(
            &app,
            "PATCH",
            &fields,
            c,
            Some(json!({"key": format!("check:{key}"), "value": "yes"})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        last = r.body;
    }
    assert_eq!(status(&last), "ready");
    assert_eq!(last["header"]["fields"]["check:logo"], "yes");
    let r = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "special_name", "value": "Новинки"})),
        None,
    )
    .await;
    assert_eq!(r.body["header"]["fields"]["special_name"], "Новинки");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_footer(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    let fields = format!("{base}/cards/footer/fields");
    let status = |body: &Value| {
        body["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["card"] == "footer")
            .unwrap()["status"]
            .clone()
    };

    // Without Gate 0 answers: navigation (catalog, about) and the optional trust rows.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let f = &r.body["footer"];
    let keys: Vec<&str> = f["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["catalog", "about", "social", "reviews"]);
    assert_eq!(f["checks"][0]["kind"], "question");
    assert_eq!(f["checks"][0]["question"], "processes_personal_data");
    assert_eq!(f["legal_status"], "not_required");
    assert_eq!(f["question_open"], true);
    // The hub is «в работе» (its showcase lists no category yet): its reasons start with the URL.
    assert_eq!(f["items"][0]["reasons"][0]["kind"], "page_url");
    assert_eq!(status(&r.body), "not_started");

    let r = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "check:catalog", "value": "yes"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let unmarked: Vec<&Value> = r.body["footer"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["kind"] == "unmarked")
        .collect();
    assert_eq!(unmarked.len(), 1);
    assert_eq!(unmarked[0]["key"], "about");
    let bad = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "offer_status", "value": "x"})),
        None,
    )
    .await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);

    // The status follows the decision only.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/cards/footer/decision"),
        c,
        Some(json!({"decision": "implemented"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(status(&r.body), "ready");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_delivery_page(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    let fields = format!("{base}/cards/delivery/fields");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let d = &r.body["delivery"];
    assert_eq!(d["sections"][0]["key"], "hero");
    assert_eq!(d["sections"][7]["key"], "seo");
    assert_eq!(d["legal"]["rules"][0]["page"], "delivery");
    assert_eq!(d["legal"]["rules"][1]["page"], "payment");
    // Without Gate 0 answers the rules are unknown.
    assert_eq!(d["assessment"]["message"]["kind"], "clarify");
    assert_eq!(d["assessment"]["target"], "terms");
    assert_eq!(d["assessment"]["total"], 6);
    let card = r.body["cards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["card"] == "delivery")
        .unwrap()["status"]
        .clone();
    assert_eq!(card, "in_progress");

    let r = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "delivery_geography", "value": "Москва"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["delivery"]["sections"][1]["status"], "in_progress");
    let r = call(
        &app,
        "PATCH",
        &fields,
        c,
        Some(json!({"key": "about_team", "value": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/cards/delivery/decision"),
        c,
        Some(json!({"decision": "excluded"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_landing(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/site-audit");
    let nil = uuid::Uuid::nil();
    let card = |body: &Value| {
        body["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["card"] == "landing")
            .unwrap()["status"]
            .clone()
    };

    // No page yet: one default «Лендинг» (nil id); it cannot be removed.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let pages = r.body["landing"]["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0]["id"], nil.to_string());
    assert_eq!(pages[0]["sections"][9]["key"], "landing_final_cta");
    assert_eq!(pages[0]["sections"][11]["key"], "seo");
    assert_eq!(card(&r.body), "not_started");

    // Editing the default page stores it as a page of its own.
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/landing-pages/{nil}/fields"),
        c,
        Some(json!({"key": "h1", "value": "Результат за 7 дней"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let own = r.body["landing"]["pages"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(own, nil.to_string());
    assert_eq!(
        r.body["landing"]["pages"][0]["sections"][0]["status"],
        "in_progress"
    );
    // «Отсутствует» moves the text into the note.
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/landing-pages/{own}/fields"),
        c,
        Some(json!({"key": "h1__flag", "value": "missing"})),
        None,
    )
    .await;
    assert_eq!(
        r.body["landing"]["pages"][0]["fields"]["h1__flagNote"],
        "Результат за 7 дней"
    );
    for body in [
        json!({"key": "landing_hero__mode", "value": "x"}),
        json!({"key": "h1__flag", "value": "x"}),
    ] {
        let r = call(
            &app,
            "PATCH",
            &format!("{base}/landing-pages/{own}/fields"),
            c,
            Some(body),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let r = call(
        &app,
        "POST",
        &format!("{base}/landing-pages/{own}/remove"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // A «Платформа» landing comes first with its name and URL; it is not renamed or removed here.
    let landing = "0193a000-0000-7000-8000-000000000001";
    let platform = json!({"pages": [
        {"id": landing, "name": "Акция", "group": "commercial", "page_type": "landing", "url": "https://a.ru/akciya"},
        {"id": "0193a000-0000-7000-8000-000000000002", "name": "Платья", "group": "commercial", "page_type": "category", "url": ""}]});
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": platform, "infra": [], "channels": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/landing-pages/{landing}/name"),
        c,
        Some(json!({"name": "Другое"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/landing-pages/{landing}/fields"),
        c,
        Some(json!({"key": "seo_title", "value": "Акция"})),
        None,
    )
    .await;
    let pages = r.body["landing"]["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0]["id"], landing);
    assert_eq!(pages[0]["linked"], true);
    assert_eq!(pages[0]["name"], "Акция");
    assert_eq!(pages[0]["url"], "https://a.ru/akciya");
    assert_eq!(pages[0]["page_status"], "in_progress");
    assert_eq!(pages[1]["id"], own.as_str());
    assert_eq!(card(&r.body), "in_progress");
    let r = call(
        &app,
        "POST",
        &format!("{base}/landing-pages/{landing}/remove"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Pages added by hand: renamed, «Не нужна», removed.
    let r = call(
        &app,
        "POST",
        &format!("{base}/landing-pages"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let added = r.body["landing"]["pages"][2]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let r = call(
        &app,
        "PUT",
        &format!("{base}/landing-pages/{added}/name"),
        c,
        Some(json!({"name": " Весна "})),
        None,
    )
    .await;
    assert_eq!(r.body["landing"]["pages"][2]["name"], "Весна");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/landing-pages/{added}/page-needed"),
        c,
        Some(json!({"page_needed": "not_needed"})),
        None,
    )
    .await;
    assert_eq!(r.body["landing"]["pages"][2]["page_status"], "not_required");
    let r = call(
        &app,
        "POST",
        &format!("{base}/landing-pages/{added}/remove"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["landing"]["pages"].as_array().unwrap().len(), 2);
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/cards/landing/fields"),
        c,
        Some(json!({"key": "h1", "value": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_landing_add_from_default(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    // «+ Добавить страницу» next to the default page shows two pages.
    let r = call(
        &app,
        "POST",
        &format!("{base}/landing-pages"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["landing"]["pages"].as_array().unwrap().len(), 2);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_cta_choices(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    // No offer yet: nothing to choose.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["cta_choices"], json!([]));
    let offer = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/offers"),
        c,
        None,
        None,
    )
    .await;
    let offer_id = offer.body["id"].as_str().unwrap().to_string();
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/offers/{offer_id}"),
        c,
        Some(json!({"cta_primary": "Заказать уборку", "cta_alternative": "Позвонить"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        r.body["cta_choices"],
        json!([{"role": "primary", "value": "Заказать уборку"}, {"role": "alternative", "value": "Позвонить"}])
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_tilda_codes(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    let uri = format!("{base}/tilda");
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["tilda"], json!([]));
    let put = |body: Value| call(&app, "PUT", &uri, c, Some(body), None);
    let r = put(json!({"block": "home:hero", "rows": ["st340 / st340a", "TS201"]})).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["tilda"],
        json!([{"block": "home:hero", "codes": ["ST340", "ST340A", "TS201"], "draft": null, "invalid": null}])
    );
    // An invalid code keeps the typed rows as a draft; the saved codes stay.
    let r = put(json!({"block": "home:hero", "rows": ["ST340", "Т183"]})).await;
    assert_eq!(
        r.body["tilda"][0]["codes"],
        json!(["ST340", "ST340A", "TS201"])
    );
    assert_eq!(r.body["tilda"][0]["draft"], json!(["ST340", "Т183"]));
    assert_eq!(r.body["tilda"][0]["invalid"], "Т183");
    // A valid save drops the draft; an empty list is «Коды Tilda не указаны».
    let r = put(json!({"block": "home:hero", "rows": [""]})).await;
    assert_eq!(r.body["tilda"][0]["codes"], json!([]));
    assert_eq!(r.body["tilda"][0]["draft"], Value::Null);
    for body in [
        json!({"block": "nope:hero", "rows": []}),
        json!({"block": "home:hero", "rows": ["A".repeat(33)]}),
    ] {
        assert_eq!(put(body).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
}

/// docs «Семантика страницы»: the list is «Ключевые слова»; «Анализировать текст», edits and the import.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_page_semantics(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/site-audit");
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["semantics"], json!([]));
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/cards/home/fields"),
        c,
        Some(json!({"key": "page_description", "value": "Доставка свежей пиццы по Москве"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    // «Анализировать текст»: descriptions first, saved as «Ключевые слова».
    let r = call(
        &app,
        "POST",
        &format!("{base}/semantics/analyze"),
        c,
        Some(json!({"page": "home"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let first = &r.body["semantics"][0];
    assert_eq!(first["page"], "home");
    assert_eq!(
        first["keywords"][0],
        json!({"value": "доставка свежей пиццы", "key": "доставка свежей пиццы", "metrics": null, "link": null, "not_relevant": false})
    );
    let count = first["keywords"].as_array().unwrap().len();
    assert!(
        r.body["home"]["fields"]["seo_keywords"]
            .as_str()
            .unwrap()
            .starts_with("доставка свежей пиццы, ")
    );

    // An edit: blanks and repeats dropped.
    let uri = format!("{base}/semantics");
    let put = |body: Value| call(&app, "PUT", &uri, c, Some(body), None);
    let r = put(
        json!({"page": "home", "keywords": ["пицца москва", "", "Пицца  Москва", "пицца на дом"]}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["home"]["fields"]["seo_keywords"],
        "пицца москва, пицца на дом"
    );
    assert!(count > 2);

    // Import on the default «Лендинг» page: preview, then add with metrics.
    let rows = json!([
        ["Фраза", "Объём показов/мес"],
        ["пицца с грибами", "120"],
        ["Итого", "120"]
    ]);
    let r = call(
        &app,
        "POST",
        &format!("{base}/semantics/import/preview"),
        c,
        Some(json!({"rows": rows})),
        None,
    )
    .await;
    assert_eq!(r.body, json!({"guru_format": false, "count": 1}));
    let page = format!("landing:{}", uuid::Uuid::nil());
    let r = call(
        &app,
        "POST",
        &format!("{base}/semantics/import"),
        c,
        Some(json!({"page": page, "mode": "add", "rows": rows})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    // The default page became a page of its own.
    let page = format!(
        "landing:{}",
        r.body["landing"]["pages"][0]["id"].as_str().unwrap()
    );
    let landing = r.body["semantics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["page"] == page)
        .unwrap()
        .clone();
    assert_eq!(
        landing["keywords"],
        json!([{"value": "пицца с грибами", "key": "пицца с грибами", "metrics": {"vol": "120"}, "link": null, "not_relevant": false}])
    );
    // Retyped in place: the metrics follow; removed: they go.
    let r = put(json!({"page": page, "keywords": ["пицца с грибами и сыром"]})).await;
    let landing = r.body["semantics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["page"] == page)
        .unwrap()
        .clone();
    assert_eq!(landing["keywords"][0]["metrics"], json!({"vol": "120"}));

    // A file longer than a page text (2000 characters) is imported whole, and «Ключевые слова» keeps it.
    let mut long = vec![json!(["Фраза", "Объём показов/мес"])];
    long.extend((0..150).map(|i| json!([format!("купить пиццу с доставкой вариант {i}"), "10"])));
    let r = call(
        &app,
        "POST",
        &format!("{base}/semantics/import"),
        c,
        Some(json!({"page": "home", "mode": "replace", "rows": long})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let text = r.body["home"]["fields"]["seo_keywords"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(text.chars().count() > 2000);
    assert_eq!(
        r.body["semantics"][0]["keywords"].as_array().unwrap().len(),
        150
    );
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/cards/home/fields"),
        c,
        Some(json!({"key": "seo_keywords", "value": format!("{text}, ещё одна")})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    for body in [
        json!({"page": "cookie", "keywords": []}),
        json!({"page": "categories:x", "keywords": []}),
    ] {
        assert_eq!(put(body).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let r = put(json!({"page": format!("categories:{}", uuid::Uuid::nil()), "keywords": []})).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs «Image upload»: an uploaded image is stored, served to members only and kept as the field value.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_image_upload(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}/site-images");
    let send = |method: &str, uri: String, cookie: Option<String>, body: Vec<u8>| {
        let mut req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/octet-stream");
        if let Some(c) = cookie {
            req = req.header(header::COOKIE, c);
        }
        app.clone().oneshot(req.body(Body::from(body)).unwrap())
    };
    let webp = b"RIFF\x10\0\0\0WEBPVP8 data".to_vec();
    let res = send(
        "POST",
        format!("{base}?name=hero.webp"),
        Some(cookie.clone()),
        webp.clone(),
    )
    .await
    .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let value = body["value"].as_str().unwrap().to_owned();
    assert!(
        value.starts_with(&format!("{base}/")) && value.ends_with("#hero.webp"),
        "{value}"
    );
    let path = value.split('#').next().unwrap().to_owned();

    let res = send("GET", path.clone(), Some(cookie.clone()), Vec::new())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "image/webp");
    assert_eq!(
        res.into_body().collect().await.unwrap().to_bytes().to_vec(),
        webp
    );

    // The value is kept in an image field.
    let c = Some(cookie.as_str());
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/site-audit/cards/home/fields"),
        c,
        Some(json!({"key": "hero_image", "value": value})),
        None,
    )
    .await;
    assert_eq!(r.body["home"]["fields"]["hero_image"], value.as_str());

    let bad = send(
        "POST",
        base.clone(),
        Some(cookie.clone()),
        b"<svg/>".to_vec(),
    )
    .await
    .unwrap();
    assert_eq!(bad.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let big = send(
        "POST",
        base.clone(),
        Some(cookie),
        [b"\x89PNG\r\n\x1a\n".to_vec(), vec![0; 950 * 1024]].concat(),
    )
    .await
    .unwrap();
    assert_eq!(big.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let other = register(&app, "other@example.com").await;
    let res = send("GET", path, Some(other.clone()), Vec::new())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let res = send("POST", base, Some(other), webp).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_product_page(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let pizza = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let pizza = pizza.body["id"].as_str().unwrap().to_owned();
    let product = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(
            json!({"name": "Маргарита", "continuum": "pure_product", "primary_category_id": pizza}),
        ),
        None,
    )
    .await;
    let product = product.body["id"].as_str().unwrap().to_owned();
    let audit = format!("{base}/site-audit");
    let page = format!("{audit}/product-pages/{product}");

    // No page until «+ Добавить содержимое»; edits need one.
    let r = call(&app, "GET", &audit, c, None, None).await;
    assert_eq!(r.body["products"], json!([]));
    assert_eq!(r.body["product_card_products"], json!([product]));
    let field = |key: &str, value: &str| json!({"key": key, "value": value});
    let r = call(
        &app,
        "PATCH",
        &format!("{page}/fields"),
        c,
        Some(field("price", "500")),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    let r = call(&app, "POST", &page, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let p = &r.body["products"][0];
    assert_eq!(p["product_id"], product.as_str());
    assert_eq!(p["status"], "in_progress");
    assert_eq!(p["fields"]["h1"], "Маргарита");
    assert_eq!(p["fields"]["final_cta_button"], "Отправить заявку");
    assert_eq!(
        p["fields"]["final_cta_destination"],
        "Попап BF502N с формой"
    );
    assert_eq!(p["sections"].as_array().unwrap().len(), 11);
    assert_eq!(
        p["sections"][0],
        json!({"section": "hero", "status": "in_progress", "decision": null, "tilda": "ST210"})
    );
    assert_eq!(p["path"][1]["name"], "Каталог (Хаб)");
    assert_eq!(p["path"][2]["name"], "Пицца");
    assert_eq!(p["path"][3], json!({"name": "Маргарита", "href": null}));
    // Adding again keeps the page.
    let r = call(&app, "POST", &page, c, None, None).await;
    assert_eq!(r.body["products"].as_array().unwrap().len(), 1);

    let r = call(
        &app,
        "PATCH",
        &format!("{page}/fields"),
        c,
        Some(field("h1", "Пицца Маргарита")),
        None,
    )
    .await;
    assert_eq!(r.body["products"][0]["fields"]["h1"], "Пицца Маргарита");
    for bad in [field("name", "x"), field("reviews_has_cases", "maybe")] {
        let r = call(&app, "PATCH", &format!("{page}/fields"), c, Some(bad), None).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Only an explicit confirmation of the section captures its current fields.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/profile"),
        c,
        Some(json!({"website":"https://shop.test"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app, "PUT", &format!("{base}/marketing-system"), c,
        Some(json!({"platform": {"products": {product.clone(): "https://shop.test/margarita"}}, "infra": [], "channels": []})), Some("0"),
    ).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let comparison = format!("{base}/traffic-readiness/page-content/{product}");
    for (key, value) in [
        ("price", "500 ₽"),
        ("seo_title", "Пицца"),
        ("seo_description", "Описание"),
    ] {
        let r = call(
            &app,
            "PATCH",
            &format!("{page}/fields"),
            c,
            Some(field(key, value)),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(
        &app,
        "PUT",
        &format!("{page}/sections/seo/decision"),
        c,
        Some(json!({"decision":"implemented"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &comparison, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let fields = r.body["fields"].as_array().unwrap();
    let get = |key| fields.iter().find(|f| f["key"] == key).unwrap();
    assert_eq!(get("price")["verdict"], "not_confirmed");
    assert_eq!(get("seo_title")["expected"], "Пицца");
    assert_eq!(get("seo_title")["verdict"], "not_checked");
    // A reserved .test site is rejected before any external network access. The failed observation is saved.
    for _ in 0..2 {
        let r = call(&app, "POST", &comparison, c, None, None).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        assert_eq!(r.body["latest"]["error"], "InvalidDomain");
        let fields = r.body["fields"].as_array().unwrap();
        assert_eq!(
            fields.iter().find(|f| f["key"] == "seo_title").unwrap()["verdict"],
            "unverifiable"
        );
    }
    let r = call(
        &app,
        "PATCH",
        &format!("{page}/fields"),
        c,
        Some(field("seo_title", "Новый заголовок")),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &comparison, c, None, None).await;
    let fields = r.body["fields"].as_array().unwrap();
    let get = |key| fields.iter().find(|f| f["key"] == key).unwrap();
    assert_eq!(get("seo_title")["verdict"], "stale");
    assert_eq!(get("seo_description")["verdict"], "unverifiable");

    // «Реализовано» / «Не учитывать» per section; the card is ready when every counted section is.
    let decide = |section: &str| format!("{page}/sections/{section}/decision");
    let r = call(
        &app,
        "PUT",
        &decide("gallery"),
        c,
        Some(json!({"decision": "excluded"})),
        None,
    )
    .await;
    assert_eq!(
        r.body["products"][0]["sections"][1]["status"],
        "not_required"
    );
    for s in [
        "hero",
        "delivery",
        "meaning",
        "creation",
        "reviews",
        "final_cta",
        "related",
        "page_semantics",
        "page_heading",
        "seo",
    ] {
        call(
            &app,
            "PUT",
            &decide(s),
            c,
            Some(json!({"decision": "implemented"})),
            None,
        )
        .await;
    }
    let r = call(&app, "GET", &audit, c, None, None).await;
    assert_eq!(r.body["products"][0]["status"], "ready");
    let r = call(
        &app,
        "PUT",
        &decide("hero"),
        c,
        Some(json!({"decision": null})),
        None,
    )
    .await;
    assert_eq!(r.body["products"][0]["status"], "in_progress");
    assert_eq!(
        r.body["products"][0]["sections"][0]["decision"],
        Value::Null
    );

    // «Семантика страницы» and Tilda codes of the product page.
    let r = call(
        &app,
        "PUT",
        &format!("{audit}/semantics"),
        c,
        Some(json!({"page": format!("product:{product}"), "keywords": ["пицца маргарита"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["products"][0]["fields"]["seo_keywords"],
        "пицца маргарита"
    );
    let r = call(
        &app,
        "PUT",
        &format!("{audit}/tilda"),
        c,
        Some(json!({"block": "product:hero", "rows": ["ST210", "ST305"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    // A service gets «Страница услуги», not this card.
    let service = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(json!({"name": "Доставка", "continuum": "pure_service"})),
        None,
    )
    .await;
    let service = service.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{audit}/product-pages/{service}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Another project's product is not found.
    let other = new_project(&app, &cookie).await;
    let r = call(
        &app,
        "POST",
        &format!("/api/projects/{other}/site-audit/product-pages/{product}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_demand_workspace(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let pizza = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(
            json!({"name": "Маргарита", "continuum": "pure_product", "primary_category_id": pizza}),
        ),
        None,
    )
    .await;
    let product = r.body["id"].as_str().unwrap().to_owned();
    let uri = format!("{base}/products/{product}/demand");
    let foundation_uri = format!("{base}/products/{product}/foundation");
    let foundation = || call(&app, "GET", &foundation_uri, c, None, None);

    // Nothing yet.
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(
        r.body["progress"],
        "Товар: Маргарита · 0 из 3 блоков готово"
    );
    assert_eq!(
        r.body["summary"],
        "0 фраз · 0 в JTBD · 0 вне JTBD · 0 без оценки релевантности"
    );
    assert_eq!(r.body["selections"][0]["totals"][3]["label"], "—");
    assert_eq!(
        r.body["selections"][0]["benchmarks"][0]["title"],
        "Недостаточно данных для CTR"
    );
    let summary = foundation().await;
    assert_eq!(summary.status, StatusCode::OK, "{:?}", summary.body);
    assert_eq!(summary.body["jtbd"], json!([]));

    // A confirmed Gate 0 phrase and the main JTBD; the phrase shares «маргарит» with the product name → JTBD №1.
    let keywords = format!("{base}/products/{product}/keywords");
    for value in ["маргарита с доставкой", "пицца москва"] {
        let r = call(&app, "POST", &keywords, c, None, None).await;
        let id = r.body["id"].as_str().unwrap().to_owned();
        let r = call(
            &app,
            "PATCH",
            &format!("{base}/keywords/{id}"),
            c,
            Some(json!({"value": value})),
            Some("1"),
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let jtbd = format!("{base}/products/{product}/jtbd");
    let r = call(&app, "POST", &jtbd, c, None, None).await;
    let main = r.body["id"].as_str().unwrap().to_owned();
    call(
        &app,
        "PATCH",
        &format!("{base}/jtbd/{main}"),
        c,
        Some(
            json!({"situation": "вечером", "desired_action": "поужинать", "result": "не готовить"}),
        ),
        Some("1"),
    )
    .await;
    let r = call(&app, "GET", &uri, c, None, None).await;
    let phrases = r.body["phrases"].as_array().unwrap();
    assert_eq!(phrases.len(), 2);
    assert_eq!(phrases[0]["sources"], json!(["gate0"]));
    assert_eq!(phrases[0]["bucket"], "primary");
    assert_eq!(phrases[1]["bucket"], "pending");
    assert_eq!(phrases[0]["stored"], false);
    assert_eq!(r.body["status"], "in_progress");
    assert_eq!(
        r.body["progress"],
        "Товар: Маргарита · 2 из 3 блоков готово"
    );
    assert_eq!(r.body["counts"]["primary"], 1);
    assert_eq!(r.body["jtbd"][0]["number"], 1);
    assert_eq!(foundation().await.body["jtbd"][0]["final_count"], 1);

    // A metric stores the phrase; all six → the third block is ready.
    let key = "пицца москва";
    for (metric, value) in [
        ("vol", "100"),
        ("query_count", "40"),
        ("forecast_clicks", "12"),
        ("click_price", "20"),
        ("bid", "25"),
        ("forecast_budget", "240"),
    ] {
        let r = call(
            &app,
            "PUT",
            &format!("{uri}/metric"),
            c,
            Some(json!({"key": key, "metric": metric, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["phrases"][1]["stored"], true);
    assert_eq!(r.body["status"], "ready");
    let all = &r.body["selections"][0];
    assert_eq!(all["filter"], "all");
    assert_eq!(all["totals"][0]["label"], "100");
    assert_eq!(all["benchmarks"][0]["title"], "CTR группы: 12%");

    // «+ Добавить запрос в анализ», duplicates refused; retype; remove.
    let phrases_uri = format!("{uri}/phrases");
    let add = |value: &str| {
        call(
            &app,
            "POST",
            &phrases_uri,
            c,
            Some(json!({"value": value})),
            None,
        )
    };
    let r = add("пицца на дом").await;
    assert_eq!(r.body["phrases"].as_array().unwrap().len(), 3);
    assert_eq!(
        add("Пицца  на дом").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let r = call(
        &app,
        "POST",
        &format!("{uri}/phrases/rename"),
        c,
        Some(json!({"key": "пицца на дом", "value": "пицца в офис"})),
        None,
    )
    .await;
    assert_eq!(r.body["phrases"][2]["phrase"], "пицца в офис");
    let r = call(
        &app,
        "POST",
        &format!("{uri}/phrases/to-candidates"),
        c,
        Some(json!({"key": "пицца в офис"})),
        None,
    )
    .await;
    assert_eq!(r.body["phrases"].as_array().unwrap().len(), 2);
    assert_eq!(r.body["card"]["rows"][0]["origin"], "analysis");
    assert_eq!(r.body["card"]["keywords"][0]["value"], "пицца в офис");

    // JTBD moves: an additional JTBD, «Вне JTBD», back to automatic; relevance.
    let r = call(&app, "POST", &jtbd, c, None, None).await;
    let extra = r.body["id"].as_str().unwrap().to_owned();
    let assign = |key: &str, bucket: Value| {
        let (app, uri) = (&app, format!("{uri}/assignment"));
        let key = key.to_owned();
        async move {
            call(
                app,
                "PUT",
                &uri,
                c,
                Some(json!({"key": key, "bucket": bucket})),
                None,
            )
            .await
        }
    };
    let r = assign(key, json!(format!("additional:{extra}"))).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["phrases"][1]["bucket"],
        format!("additional:{extra}")
    );
    assert_eq!(r.body["counts"][format!("additional:{extra}")], 1);
    let summary = foundation().await;
    assert_eq!(summary.body["jtbd"].as_array().unwrap().len(), 1);
    assert_eq!(summary.body["jtbd"][0]["id"], main);
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/jtbd/{extra}"),
        c,
        Some(json!({"situation": "днём", "desired_action": "пообедать", "result": "успеть"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let summary = foundation().await;
    assert_eq!(summary.body["jtbd"][1]["id"], extra);
    assert_eq!(summary.body["jtbd"][1]["final_count"], 1);
    assert_eq!(
        assign(
            key,
            json!("additional:00000000-0000-0000-0000-000000000000")
        )
        .await
        .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let r = assign("маргарита с доставкой", json!("pending")).await;
    assert_eq!(r.body["phrases"][0]["bucket"], "pending");
    assert_eq!(foundation().await.body["jtbd"][0]["final_count"], 0);
    let r = assign("маргарита с доставкой", Value::Null).await;
    assert_eq!(r.body["phrases"][0]["bucket"], "primary");
    // Removing the JTBD sends its phrases out of JTBD.
    call(
        &app,
        "DELETE",
        &format!("{base}/jtbd/{extra}"),
        c,
        None,
        None,
    )
    .await;
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["phrases"][1]["bucket"], "pending");
    assert_eq!(foundation().await.body["jtbd"].as_array().unwrap().len(), 1);
    let r = call(
        &app,
        "PUT",
        &format!("{uri}/relevance"),
        c,
        Some(json!({"key": key, "relevance": "high"})),
        None,
    )
    .await;
    assert_eq!(r.body["phrases"][1]["relevance"], "high");
    assert_eq!(
        r.body["summary"],
        "2 фразы · 1 в JTBD · 1 вне JTBD · 1 без оценки релевантности"
    );

    // «Компания»: a confirmed company keyword with the product's metrics.
    let r = assign(key, json!("company")).await;
    assert_eq!(r.body["phrases"][1]["bucket"], "company");
    let r = call(
        &app,
        "GET",
        &format!("{base}/company-demand"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["rows"][0]["phrase"], "пицца москва");
    assert_eq!(r.body["rows"][0]["values"][0], "100");

    for number in 1..=10 {
        let r = add(&format!("маргарита вариант {number}")).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = add("доставка роллов").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["counts"]["all"], 13);
    assert_eq!(r.body["counts"]["outside"], 2);
    assert_eq!(r.body["counts"]["primary"], 11);
    let summary = foundation().await;
    assert_eq!(summary.status, StatusCode::OK, "{:?}", summary.body);
    assert_eq!(
        summary.body["jtbd"][0]["final_count"],
        r.body["counts"]["primary"]
    );

    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(json!({"name": "Овощной салат", "primary_category_id": pizza})),
        None,
    )
    .await;
    let salad = r.body["id"].as_str().unwrap();
    let salad_jtbd = call(
        &app,
        "POST",
        &format!("{base}/products/{salad}/jtbd"),
        c,
        None,
        None,
    )
    .await;
    let salad_id = salad_jtbd.body["id"].as_str().unwrap();
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/jtbd/{salad_id}"),
        c,
        Some(json!({"situation": "днём", "desired_action": "пообедать", "result": "успеть"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "GET",
        &format!("{base}/products/{salad}/foundation"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["jtbd"][0]["final_count"], 0);
    let other_cookie = register(&app, "other@example.com").await;
    let r = call(
        &app,
        "GET",
        &foundation_uri,
        Some(&other_cookie),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    let other = "00000000-0000-0000-0000-000000000001";
    let r = call(
        &app,
        "GET",
        &format!("{base}/products/{other}/demand"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_unit_economics(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let pizza = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(
            json!({"name": "Маргарита", "continuum": "pure_product", "primary_category_id": pizza}),
        ),
        None,
    )
    .await;
    let product = r.body["id"].as_str().unwrap().to_owned();
    let uri = format!("{base}/products/{product}/unit-economics");

    // First opening: a seed, not saved, «Не начато»; no goal → no plan.
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["saved"], false);
    assert_eq!(r.body["version"], 0);
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(r.body["direction"], "Пицца");
    assert_eq!(r.body["model"]["product"]["name"], "Маргарита");
    assert_eq!(r.body["model"]["product"]["type"], "product");
    assert_eq!(r.body["plan"]["volume"], json!(null));
    assert_eq!(r.body["calc"]["checklist"][0]["code"], "dates");

    // The business goal gives the period and the sales plan.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/products/{product}/goal"),
        c,
        Some(json!({"metric": "sales", "mode": "range", "start": "2026-01-01", "end": "2026-01-31", "target": "100"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let model = json!({
        "materials": [], "labor": [],
        "budgets": [{"id": "b1", "name": "Директ", "category": "Реклама и продажи", "amount": "5000"}],
        "product": {"name": "Маргарита", "type": "product", "base_materials": [], "work": [], "extra_materials": [],
                    "individual": [{"id": "i1", "name": "Тесто и начинка", "amount": "300"}], "quality_loss": ""},
        "pricing": {"markup": "50", "fees": "10", "round": "100", "actual": ""}
    });
    let missing = call(&app, "PUT", &uri, c, Some(model.clone()), None).await;
    assert_eq!(missing.status, StatusCode::PRECONDITION_REQUIRED);
    let r = call(&app, "PUT", &uri, c, Some(model), Some("0")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["saved"], true);
    assert_eq!(r.body["version"], 1);
    assert_eq!(r.body["status"], "ready");
    assert_eq!(r.body["plan"]["volume"], 100.0);
    assert_eq!(r.body["calc"]["full"], 350.0);
    assert_eq!(r.body["calc"]["recommended"], 600.0);
    assert_eq!(r.body["calc"]["published"]["aov"], 600.0);
    assert_eq!(r.body["calc"]["price_status"]["kind"], "check");

    let mut price_edit = r.body["model"].clone();
    price_edit["pricing"]["actual"] = json!("720");
    let mut fee_edit = r.body["model"].clone();
    fee_edit["pricing"]["fees"] = json!("12");
    let (price, fee) = tokio::join!(
        call(&app, "PUT", &uri, c, Some(price_edit.clone()), Some("1")),
        call(&app, "PUT", &uri, c, Some(fee_edit.clone()), Some("1")),
    );
    let (accepted, conflict, accepted_model) = if price.status == StatusCode::OK {
        (price, fee, price_edit)
    } else {
        (fee, price, fee_edit)
    };
    assert_eq!(accepted.status, StatusCode::OK, "{:?}", accepted.body);
    assert_eq!(accepted.body["version"], 2);
    assert_eq!(accepted.body["model"], accepted_model);
    assert_eq!(conflict.status, StatusCode::CONFLICT, "{:?}", conflict.body);
    assert_eq!(
        conflict.body["error"]["details"]["current"]["model"],
        accepted_model
    );
    assert_eq!(conflict.body["error"]["details"]["current"]["version"], 2);
    let repeated = call(&app, "PUT", &uri, c, Some(accepted_model), Some("1")).await;
    assert_eq!(repeated.status, StatusCode::OK);
    assert_eq!(repeated.body["version"], 2);

    // The list: «1 из 1 направлений · 1 из 1 продуктов / услуг готово».
    let r = call(
        &app,
        "GET",
        &format!("{base}/unit-economics"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["ready_directions"], 1);
    assert_eq!(r.body["ready_products"], 1);
    assert_eq!(r.body["products"], 1);
    assert_eq!(r.body["directions"][0]["products"][0]["status"], "ready");

    // A wrong unit is refused.
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"materials": [{"id": "m", "unit": "ведро"}]})),
        Some("2"),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    assert_eq!(
        r.body["error"]["message"],
        "Выберите единицу измерения из списка"
    );

    // «Сбросить расчёт»: an empty calculator is «Не начато».
    let r = call(&app, "PUT", &uri, c, Some(json!({})), Some("2")).await;
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(r.body["model"]["product"]["name"], "");
    assert_eq!(r.body["version"], 3);
    // Gate 0 and Gate 1 use the same explicitly confirmed order calculation.
    let mut confirmed = json!({
        "budgets":[{"id":"ads","category":"Реклама и продажи","amount":"10000"}],
        "product":{"individual":[{"id":"goods","name":"Состав заказа","amount":"600"}]},
        "pricing":{"actual":"2000","fees":"10","order_units":"1","order_refunds":"0","target_order_profit":"400"}
    });
    let saved = call(&app, "PUT", &uri, c, Some(confirmed.clone()), Some("3")).await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    assert_eq!(
        saved.body["calc"]["order_economics"]["break_even_cpa"],
        1200.0
    );
    assert_eq!(saved.body["calc"]["order_economics"]["allowed_cpa"], 800.0);
    let goal_uri = format!("{base}/products/{product}/goal");
    let goal = call(&app, "GET", &goal_uri, c, None, None).await;
    assert_eq!(goal.body["order_economics"]["model_version"], 4);
    assert_eq!(goal.body["order_economics"]["limits"]["allowed_cpa"], 800.0);
    confirmed["pricing"]["actual"] = json!("2100");
    let saved = call(&app, "PUT", &uri, c, Some(confirmed), Some("4")).await;
    assert_eq!(saved.body["calc"]["order_economics"]["allowed_cpa"], 890.0);
    let goal = call(&app, "GET", &goal_uri, c, None, None).await;
    assert_eq!(goal.body["order_economics"]["model_version"], 5);
    assert_eq!(goal.body["order_economics"]["limits"]["allowed_cpa"], 890.0);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_comparison_workspace(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let pizza = r.body["id"].as_str().unwrap().to_owned();
    let mut products = Vec::new();
    for name in ["Маргарита", "Пепперони"] {
        let r = call(
            &app,
            "POST",
            &format!("{base}/products"),
            c,
            Some(json!({"name": name, "continuum": "pure_product", "primary_category_id": pizza})),
            None,
        )
        .await;
        products.push(r.body["id"].as_str().unwrap().to_owned());
    }
    let product = products[0].clone();
    let uri = format!("{base}/products/{product}/comparison");

    // No JTBD yet: no phrases; «0 из 5 ответов».
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(r.body["phrases"], json!([]));
    assert_eq!(r.body["criteria_total"], 5);
    assert_eq!(r.body["criteria_answered"], 0);
    assert_eq!(r.body["own"]["name"], "Маргарита");

    // A main JTBD and a product phrase in it with a frequency.
    for p in &products {
        let jtbd = format!("{base}/products/{p}/jtbd");
        let r = call(&app, "POST", &jtbd, c, None, None).await;
        let main = r.body["id"].as_str().unwrap().to_owned();
        call(
            &app,
            "PATCH",
            &format!("{base}/jtbd/{main}"),
            c,
            Some(json!({"situation": "вечером", "desired_action": "поужинать", "result": "не готовить"})),
            Some("1"),
        )
        .await;
        let r = call(
            &app,
            "POST",
            &format!("{base}/products/{p}/demand/phrases"),
            c,
            Some(json!({"value": "пицца на ужин"})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        let r = call(
            &app,
            "PUT",
            &format!("{base}/products/{p}/demand/assignment"),
            c,
            Some(json!({"key": "пицца на ужин", "bucket": "primary"})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        let r = call(
            &app,
            "PUT",
            &format!("{base}/products/{p}/demand/metric"),
            c,
            Some(json!({"key": "пицца на ужин", "metric": "query_count", "value": "1 200"})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(
        r.body["jtbd"][0]["text"],
        "Когда вечером, клиент хочет поужинать, чтобы не готовить."
    );
    assert_eq!(r.body["phrases"][0]["key"], "пицца на ужин");
    assert_eq!(r.body["phrases"][0]["frequency"], 1200.0);
    assert_eq!(r.body["phrases"][0]["jtbd"], "primary");
    // «Закрывает задачу клиента» has a source (the JTBD) → «У нас: Да».
    assert_eq!(r.body["criteria"][5]["own"], "yes");
    assert_eq!(r.body["criteria_answered"], 1);

    let competitors = format!("{uri}/competitors");
    let key = "пицца на ужин";
    let r = call(
        &app,
        "POST",
        &competitors,
        c,
        Some(json!({"key": key, "domain": "12345"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "POST",
        &competitors,
        c,
        Some(json!({"key": key, "domain": "dodo.ru", "without_landing": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"]["message"], "Укажите заголовок в выдаче");
    let r = call(
        &app,
        "POST",
        &competitors,
        c,
        Some(json!({"key": key, "domain": "https://www.Dodo.ru/pizza", "title": "Додо", "name": "Додо Пицца",
            "price": "599 ₽", "ctas": ["В корзину", " "], "kind": "direct", "similar": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["notice"], "Конкурент отмечен для текущего запроса.");
    let id = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &competitors,
        c,
        Some(json!({"key": key, "domain": "dodo.ru"})),
        None,
    )
    .await;
    assert_eq!(
        r.body["notice"],
        "Существующий конкурент отмечен для текущего запроса."
    );
    assert_eq!(r.body["id"], id.as_str());

    let r = call(&app, "GET", &uri, c, None, None).await;
    let first = &r.body["competitors"][0];
    assert_eq!(first["site_domain"], "dodo.ru");
    assert_eq!(first["kind"], "direct");
    assert_eq!(first["kind_note"], "Выбран вручную · этап 2 доступен");
    assert_eq!(first["fields"]["price"], "599");
    assert_eq!(first["ctas"], json!(["В корзину"]));
    // «Та же аудитория» follows the JTBD phrases.
    assert_eq!(first["answers"][0], "yes");
    assert_eq!(r.body["phrases"][0]["counts"]["direct"], 1);
    assert_eq!(r.body["status"], "in_progress");
    assert_eq!(r.body["filled"], 3);
    assert_eq!(r.body["total"], 23);
    assert_eq!(r.body["known"][0]["scope"], "current");

    // Changes.
    let one = format!("{competitors}/{id}");
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"similarity": "no"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["competitors"][0]["kind"], "direct");
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"kind": "substitute"})),
        None,
    )
    .await;
    assert_eq!(r.body["competitors"][0]["answers"][5], "not_required");
    assert_eq!(r.body["status"], "not_started");
    call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"kind": "direct"})),
        None,
    )
    .await;
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"field": {"key": "price", "value": "1 200,5 ₽"}})),
        None,
    )
    .await;
    assert_eq!(r.body["competitors"][0]["fields"]["price"], "1200,5");
    // «Загрузить фото продукта»: only an image uploaded to this project; empty removes it.
    let photo = format!("{base}/site-images/{}#dodo.webp", uuid::Uuid::nil());
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"field": {"key": "image", "value": photo}})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["competitors"][0]["fields"]["image"], photo.as_str());
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"field": {"key": "image", "value": "https://evil.example/x.png"}})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"field": {"key": "image", "value": ""}})),
        None,
    )
    .await;
    assert_eq!(r.body["competitors"][0]["fields"]["image"], "");
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"field": {"key": "similarity", "value": "x"}})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"domain": "не сайт"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"answer": {"criterion": "task", "value": "no"}, "note": {"criterion": "task", "value": "Нет"}})),
        None,
    )
    .await;
    assert_eq!(r.body["competitors"][0]["summary"]["up"], 1);
    assert_eq!(r.body["competitors"][0]["notes"]["task"], "Нет");
    // Criteria answers stored and the 23 answers not all filled → the criteria count.
    assert_eq!(r.body["total"], 15);
    let r = call(
        &app,
        "PUT",
        &format!("{uri}/own"),
        c,
        Some(json!({"criterion": "task", "value": "no"})),
        None,
    )
    .await;
    assert_eq!(r.body["criteria"][5]["own"], "no");
    assert_eq!(r.body["competitors"][0]["summary"]["up"], 0);
    let r = call(
        &app,
        "PUT",
        &format!("{uri}/own"),
        c,
        Some(json!({"criterion": "audience", "value": "no"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Search state.
    let r = call(
        &app,
        "POST",
        &format!("{uri}/finish"),
        c,
        Some(json!({"key": key})),
        None,
    )
    .await;
    assert_eq!(r.body["phrases"][0]["finished"], true);
    let r = call(
        &app,
        "PUT",
        &format!("{uri}/selected"),
        c,
        Some(json!({"key": key, "selected": true})),
        None,
    )
    .await;
    assert_eq!(r.body["phrases"][0]["selected"], true);
    let r = call(
        &app,
        "POST",
        &format!("{uri}/finish"),
        c,
        Some(json!({"key": "нет такого"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &format!("{one}/found"),
        c,
        Some(json!({"key": key, "found": false})),
        None,
    )
    .await;
    assert_eq!(r.body["phrases"][0]["counts"]["total"], 0);
    assert_eq!(r.body["competitors"][0]["answers"][0], "no");

    // Another product reuses the data without type and similarity.
    let other = format!("{base}/products/{}/comparison", products[1]);
    let r = call(&app, "GET", &other, c, None, None).await;
    assert_eq!(r.body["known"][0]["label"], "продукта «Маргарита»");
    let r = call(
        &app,
        "POST",
        &format!("{other}/competitors"),
        c,
        Some(json!({"key": key, "domain": "dodo.ru"})),
        None,
    )
    .await;
    assert_eq!(
        r.body["notice"],
        "Данные конкурента использованы и связаны с текущим запросом."
    );
    let r = call(&app, "GET", &other, c, None, None).await;
    assert_eq!(r.body["competitors"][0]["name"], "Додо Пицца");
    assert_eq!(r.body["competitors"][0]["fields"]["price"], "1200,5");
    assert_eq!(r.body["competitors"][0]["similar"], Value::Null);
    assert_eq!(r.body["competitors"][0]["kind"], "unclassified");

    // «Удалить» archives it.
    let r = call(&app, "DELETE", &one, c, None, None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["competitors"], json!([]));
    let r = call(&app, "PATCH", &one, c, Some(json!({"name": "x"})), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_service_page(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let products = format!("{base}/products");
    let product = |body: Value| call(&app, "POST", &products, c, Some(body), None);
    let service = product(json!({"name": "Ремонт", "continuum": "pure_service"})).await;
    let service = service.body["id"].as_str().unwrap().to_owned();
    let pizza = product(json!({"name": "Маргарита", "continuum": "pure_product"})).await;
    let pizza = pizza.body["id"].as_str().unwrap().to_owned();
    let open = product(json!({"name": "Набор"})).await;
    let open = open.body["id"].as_str().unwrap().to_owned();
    let audit = format!("{base}/site-audit");
    let page = format!("{audit}/service-pages/{service}");
    let fields_uri = format!("{page}/fields");

    // Services and products without a continuum get the page; goods do not.
    let r = call(&app, "GET", &audit, c, None, None).await;
    assert_eq!(r.body["services"], json!([]));
    assert_eq!(r.body["service_page_products"], json!([service, open]));
    assert_eq!(r.body["product_card_products"], json!([pizza, open]));
    let r = call(
        &app,
        "POST",
        &format!("{audit}/service-pages/{pizza}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let field = |key: &str, value: &str| json!({"key": key, "value": value});
    let r = call(
        &app,
        "PATCH",
        &format!("{page}/fields"),
        c,
        Some(field("h1", "x")),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    let r = call(&app, "POST", &page, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let p = &r.body["services"][0];
    assert_eq!(p["name"], "Ремонт");
    assert_eq!(p["page_needed"], "needed");
    assert_eq!(p["page_status"], "not_started");
    let sections = p["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 11);
    assert_eq!(sections[0]["key"], "service_hero");
    assert_eq!(sections[0]["fields"][0], "h1");
    assert_eq!(sections[10]["key"], "seo");

    // Texts, flags with their notes; other pages' keys refused.
    let patch = |body: Value| call(&app, "PATCH", &fields_uri, c, Some(body), None);
    let r = patch(field("service_faq", "Сколько стоит?")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["services"][0]["fields"]["service_faq"],
        "Сколько стоит?"
    );
    let r = patch(field("landing_faq", "x")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = patch(field("service_faq__flag", "broken")).await;
    assert_eq!(
        r.body["services"][0]["fields"]["service_faq__flag"],
        "broken"
    );
    let r = patch(field("service_faq__flagNote", "Переписать")).await;
    assert_eq!(
        r.body["services"][0]["fields"]["service_faq__flagNote"],
        "Переписать"
    );

    let image = json!({"url": "https://example.test/after.webp", "alt": "Результат"});
    let media = json!({"after": image, "before": null});
    let hero_update = json!({"previous_media":"","value":media.to_string()});
    let r = patch(field("service_hero_media", &hero_update.to_string())).await;
    assert_eq!(r.status, StatusCode::OK);
    let r = patch(field("service_cases", "Первый кейс\nВторой кейс")).await;
    assert_eq!(r.status, StatusCode::OK);
    let list = json!({
        "source": "Первый кейс\nВторой кейс",
        "cards": [
            {"id":"first", "text":"Первый кейс", "photos":media},
            {"id":"second", "text":"Второй кейс", "photos":{"after":null,"before":null}}
        ]
    });
    let update =
        json!({"previous_source":list["source"],"previous_media":"","value":list.to_string()});
    let r = patch(field("service_cases_media", &update.to_string())).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        r.body["services"][0]["fields"]["service_cases"],
        list["source"]
    );
    assert_eq!(
        serde_json::from_str::<Value>(
            r.body["services"][0]["fields"]["service_cases_media"]
                .as_str()
                .unwrap()
        )
        .unwrap(),
        list
    );
    let stale = json!({"previous_source":"Устаревший текст","previous_media":list.to_string(),"value":list.to_string()});
    assert_eq!(
        patch(field("service_cases_media", &stale.to_string()))
            .await
            .status,
        StatusCode::CONFLICT
    );
    let stale_media =
        json!({"previous_source":list["source"],"previous_media":"","value":list.to_string()});
    assert_eq!(
        patch(field("service_cases_media", &stale_media.to_string()))
            .await
            .status,
        StatusCode::CONFLICT
    );
    let invalid = json!({"after":{"url":"http://example.test/photo.png","alt":""},"before":null});
    let invalid = json!({"previous_media":media.to_string(),"value":invalid.to_string()});
    assert_eq!(
        patch(field("service_hero_media", &invalid.to_string()))
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let r = call(&app, "GET", &audit, c, None, None).await;
    assert_eq!(
        r.body["services"][0]["fields"]["service_hero_media"],
        media.to_string()
    );
    assert_eq!(
        r.body["services"][0]["fields"]["service_faq"],
        "Сколько стоит?"
    );

    // «Использование страницы»: not needed → not required.
    let r = call(
        &app,
        "PUT",
        &format!("{page}/page-needed"),
        c,
        Some(json!({"page_needed": "not_needed"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["services"][0]["page_status"], "not_required");
    assert_eq!(r.body["services"][0]["status"], "not_required");
    call(
        &app,
        "PUT",
        &format!("{page}/page-needed"),
        c,
        Some(json!({"page_needed": "needed"})),
        None,
    )
    .await;

    // The card-level decision: «Реализовано» → ready for every service, then cleared.
    let decide = |kind: &str, d: Value| {
        let (app, uri) = (&app, format!("{audit}/product-cards/{kind}/decision"));
        async move { call(app, "PUT", &uri, c, Some(json!({"decision": d})), None).await }
    };
    let r = decide("service-page", json!("implemented")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["service_page_decision"], "implemented");
    assert_eq!(r.body["services"][0]["status"], "ready");
    assert_eq!(r.body["product_card_decision"], Value::Null);
    let r = decide("service-page", Value::Null).await;
    assert_eq!(r.body["services"][0]["status"], "not_started");
    assert_eq!(
        decide("nope", Value::Null).await.status,
        StatusCode::BAD_REQUEST
    );
    call(
        &app,
        "POST",
        &format!("{audit}/product-pages/{open}"),
        c,
        None,
        None,
    )
    .await;
    let r = decide("product-card", json!("excluded")).await;
    assert_eq!(r.body["products"][0]["status"], "not_required");

    // «Семантика страницы» of the service page.
    let r = call(
        &app,
        "PUT",
        &format!("{audit}/semantics"),
        c,
        Some(json!({"page": format!("service:{service}"), "keywords": ["ремонт квартир"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["services"][0]["fields"]["seo_keywords"],
        "ремонт квартир"
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_product_page_lists(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let mut ids = Vec::new();
    for name in ["Маргарита", "Пепперони"] {
        let r = call(
            &app,
            "POST",
            &format!("{base}/products"),
            c,
            Some(json!({"name": name})),
            None,
        )
        .await;
        ids.push(r.body["id"].as_str().unwrap().to_owned());
    }
    let (marg, pep) = (&ids[0], &ids[1]);
    let audit = format!("{base}/site-audit/product-pages");
    for p in &ids {
        call(&app, "POST", &format!("{audit}/{p}"), c, None, None).await;
    }
    let page = |body: &Value| {
        body["products"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["product_id"] == marg.as_str())
            .cloned()
            .unwrap()
    };
    let image = |n: u128, name: &str| {
        format!(
            "/api/projects/{project}/site-images/{}#{name}",
            uuid::Uuid::from_u128(n)
        )
    };

    // Two empty conditions to start; add, edit, remove.
    let r = call(&app, "GET", &format!("{base}/site-audit"), c, None, None).await;
    let conditions = page(&r.body)["conditions"].as_array().unwrap().clone();
    assert_eq!(conditions.len(), 2);
    let first = conditions[0]["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{audit}/{marg}/conditions"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(page(&r.body)["conditions"].as_array().unwrap().len(), 3);
    let r = call(
        &app,
        "PATCH",
        &format!("{audit}/{marg}/conditions/{first}"),
        c,
        Some(json!({"key": "title", "value": "Курьер за 30 минут"})),
        None,
    )
    .await;
    assert_eq!(
        page(&r.body)["conditions"][0]["title"],
        "Курьер за 30 минут"
    );
    let second = page(&r.body)["conditions"][1]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{audit}/{marg}/conditions/{second}/remove"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(page(&r.body)["conditions"].as_array().unwrap().len(), 2);
    let r = call(
        &app,
        "PATCH",
        &format!("{audit}/{marg}/conditions/{first}"),
        c,
        Some(json!({"key": "x", "value": ""})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Gallery: opaque names renamed, the first photo is the main one, at most four.
    let opaque = "0123456789abcdef0123456789abcdef.webp";
    let r = call(
        &app,
        "POST",
        &format!("{audit}/{marg}/photos"),
        c,
        Some(json!({"values": [image(1, opaque), image(2, "side.webp")]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let p = page(&r.body);
    let named = image(
        1,
        "%D0%9C%D0%B0%D1%80%D0%B3%D0%B0%D1%80%D0%B8%D1%82%D0%B0%20%E2%80%94%20%D1%84%D0%BE%D1%82%D0%BE%201.webp",
    );
    assert_eq!(p["photos"], json!([named, image(2, "side.webp")]));
    assert_eq!(p["main_photo"], named.as_str());
    let r = call(
        &app,
        "PUT",
        &format!("{audit}/{marg}/photos/main"),
        c,
        Some(json!({"value": image(2, "side.webp")})),
        None,
    )
    .await;
    assert_eq!(page(&r.body)["main_photo"], image(2, "side.webp").as_str());
    let r = call(
        &app,
        "POST",
        &format!("{audit}/{marg}/photos"),
        c,
        Some(json!({"values": [image(3, "a"), image(4, "b"), image(5, "c")]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "POST",
        &format!("{audit}/{marg}/photos"),
        c,
        Some(json!({"values": ["https://x.ru/a.png"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "POST",
        &format!("{audit}/{marg}/photos/remove"),
        c,
        Some(json!({"value": image(2, "side.webp")})),
        None,
    )
    .await;
    assert_eq!(page(&r.body)["main_photo"], named.as_str());

    // Meaning photo and reviews are page texts; photos must be uploads of this project.
    let field = |key: &str, value: String| json!({"key": key, "value": value});
    let r = call(
        &app,
        "PATCH",
        &format!("{audit}/{marg}/fields"),
        c,
        Some(field("review_1_photo", "https://x.ru/a.png".into())),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PATCH",
        &format!("{audit}/{marg}/fields"),
        c,
        Some(field("review_1_photo", image(6, "client.webp"))),
        None,
    )
    .await;
    assert_eq!(
        page(&r.body)["fields"]["review_1_photo"],
        image(6, "client.webp").as_str()
    );
    call(
        &app,
        "PATCH",
        &format!("{audit}/{marg}/fields"),
        c,
        Some(field("meaning_title", "Тесто 72 часа".into())),
        None,
    )
    .await;

    // «Скопировать из карточки»: Маргарита is offered to Пепперони for both blocks.
    let r = call(&app, "GET", &format!("{base}/site-audit"), c, None, None).await;
    let pepperoni = r.body["products"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["product_id"] == pep.as_str())
        .unwrap()
        .clone();
    assert_eq!(
        pepperoni["delivery_sources"],
        json!([{"product_id": marg, "name": "Маргарита"}])
    );
    assert_eq!(pepperoni["meaning_sources"][0]["name"], "Маргарита");
    assert_eq!(page(&r.body)["delivery_sources"], json!([]));
    let copy = |block: &str, from: &str| json!({"block": block, "from": from});
    let r = call(
        &app,
        "POST",
        &format!("{audit}/{pep}/copy"),
        c,
        Some(copy("delivery", marg)),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let copied = r.body["products"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["product_id"] == pep.as_str())
        .unwrap()
        .clone();
    assert_eq!(copied["conditions"].as_array().unwrap().len(), 1);
    assert_eq!(copied["conditions"][0]["title"], "Курьер за 30 минут");
    assert_ne!(copied["conditions"][0]["id"], json!(first));
    let r = call(
        &app,
        "POST",
        &format!("{audit}/{pep}/copy"),
        c,
        Some(copy("meaning", marg)),
        None,
    )
    .await;
    let copied = r.body["products"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["product_id"] == pep.as_str())
        .unwrap()
        .clone();
    assert_eq!(copied["fields"]["meaning_title"], "Тесто 72 часа");
    let r = call(
        &app,
        "POST",
        &format!("{audit}/{marg}/copy"),
        c,
        Some(copy("meaning", marg)),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_company_services(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let ids: Vec<&str> = r.body["services"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "company-yandex-business",
            "company-telegram-ads",
            "company-meta-ads",
            "company-ga4",
            "company-gsc",
            "company-google-ads",
            "company-leads",
            "company-yandex-direct",
            "company-yandex-metrika",
            "company-vk",
            "company-vk-ads"
        ]
    );
    assert_eq!(r.body["website"], "");
    assert_eq!(r.body["services"][1]["status"], "not_started");
    assert_eq!(r.body["services"][1]["total"], 4);
    assert_eq!(r.body["services"][1]["sectioned"], false);
    // Яндекс Бизнес: titled groups, steps numbered 01–05 with a checkbox.
    assert_eq!(r.body["services"][0]["sectioned"], false);
    assert_eq!(
        r.body["services"][0]["sections"][1]["title"],
        "Сайт и отзывы"
    );
    assert_eq!(
        r.body["services"][0]["sections"][1]["steps"][0]["site_context"],
        true
    );
    assert_eq!(
        r.body["services"][3]["sections"][0]["title"],
        "Ресурс и веб-поток"
    );
    assert_eq!(
        r.body["services"][3]["sections"][0]["steps"][2]["site_context"],
        true
    );
    assert_eq!(
        r.body["services"][3]["sections"][0]["steps"][2]["guide"][0]["links"][0]["passport"],
        true
    );
    assert_eq!(r.body["google"]["applicable"], 3);
    assert_eq!(r.body["google"]["status"], "not_started");

    // «Готово» on a step, then all of them.
    let step = |service: &str, step: &str| format!("{base}/services/{service}/steps/{step}");
    let r = call(
        &app,
        "PUT",
        &step("company-gsc", "add"),
        c,
        Some(json!({"result": "done"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["services"][4]["status"], "in_progress");
    assert_eq!(r.body["services"][4]["done"], 1);
    assert_eq!(
        r.body["services"][4]["sections"][0]["steps"][0]["state"],
        "ready"
    );
    assert_eq!(r.body["google"]["status"], "in_progress");
    let r = call(
        &app,
        "PUT",
        &step("company-gsc", "verify"),
        c,
        Some(json!({"result": "done"})),
        None,
    )
    .await;
    assert_eq!(r.body["services"][4]["status"], "ready");
    assert_eq!(r.body["google"]["ready"], 1);
    // Marking twice keeps one mark; clearing removes it.
    let r = call(
        &app,
        "PUT",
        &step("company-gsc", "verify"),
        c,
        Some(json!({"result": "done"})),
        None,
    )
    .await;
    assert_eq!(r.body["services"][4]["done"], 2);
    let r = call(
        &app,
        "PUT",
        &step("company-gsc", "verify"),
        c,
        Some(json!({"result": null})),
        None,
    )
    .await;
    assert_eq!(r.body["services"][4]["done"], 1);

    // Unknown services and steps are 404.
    let r = call(
        &app,
        "PUT",
        &step("company-nope", "add"),
        c,
        Some(json!({"result": "done"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &step("company-gsc", "nope"),
        c,
        Some(json!({"result": "done"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Gate 0 «Не требуется» turns a service off and leaves it out of the Google count.
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/marketing-system"),
        c,
        Some(
            json!({"platform": {}, "infra": [{"key": "search-console", "status": "not_needed"}],
            "channels": [{"key": "meta-feed", "status": "not_needed"}]}),
        ),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["services"][2]["status"], "not_needed");
    assert_eq!(r.body["services"][4]["status"], "not_needed");
    assert_eq!(r.body["services"][4]["done"], 0);
    assert_eq!(r.body["google"]["applicable"], 2);
    assert_eq!(r.body["google"]["ready"], 0);

    // «Приём заявок»: 1.1 needs the CRM from Gate 0; «Не получена» is a problem; only result steps fail.
    assert_eq!(r.body["services"][6]["id"], "company-leads");
    assert_eq!(r.body["services"][6]["verified"], true);
    assert_eq!(r.body["crm"], "");
    assert_eq!(
        r.body["services"][6]["sections"][0]["steps"][0]["state"],
        "needs_check"
    );
    let r = call(
        &app,
        "PUT",
        &step("company-leads", "system"),
        c,
        Some(json!({"result": "done"})),
        None,
    )
    .await;
    assert_eq!(
        r.body["services"][6]["sections"][0]["steps"][0]["state"],
        "needs_check"
    );
    assert_eq!(r.body["services"][6]["done"], 0);
    let r = call(
        &app,
        "PUT",
        &step("company-leads", "connect"),
        c,
        Some(json!({"result": "failed"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = call(
        &app,
        "PUT",
        &step("company-leads", "receive"),
        c,
        Some(json!({"result": "failed"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["services"][6]["status"], "problem");
    assert_eq!(
        r.body["services"][6]["sections"][2]["steps"][1]["ok_label"],
        "Заявка получена"
    );
    assert_eq!(
        r.body["services"][6]["sections"][2]["steps"][1]["result"],
        "failed"
    );
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/marketing-system"),
        c,
        Some(json!({"platform": {}, "infra": [{"key": "search-console", "status": "not_needed"}, {"key": "crm", "comment": "Битрикс24"}],
            "channels": [{"key": "meta-feed", "status": "not_needed"}]})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "PUT",
        &step("company-leads", "receive"),
        c,
        Some(json!({"result": "done"})),
        None,
    )
    .await;
    assert_eq!(r.body["crm"], "Битрикс24");
    assert_eq!(
        r.body["services"][6]["sections"][0]["steps"][0]["state"],
        "ready"
    );
    assert_eq!(r.body["services"][6]["done"], 2);
    assert_eq!(r.body["services"][6]["status"], "in_progress");

    // Another organization cannot read it.
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_domain_check(pool: PgPool) {
    use guru_domain::site_check;

    let app = app(pool.clone(), true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");
    let check = format!("{base}/site-check");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["domain"]["status"], "not_started");
    assert_eq!(r.body["domain"]["address"], "");
    assert_eq!(r.body["domain"]["history_count"], 0);
    assert!(r.body["domain"]["latest"].is_null());

    // No passport website: nothing to check.
    let r = call(&app, "POST", &check, c, None, None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);

    // A non-public name is refused without touching the network, and still lands in the history.
    let profile = format!("/api/projects/{project}/profile");
    let r = call(
        &app,
        "PUT",
        &profile,
        c,
        Some(json!({"website": "shop.local"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "POST", &check, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let d = &r.body["domain"];
    assert_eq!(d["status"], "in_progress");
    assert_eq!(d["address"], "");
    assert_eq!(d["history_count"], 1);
    assert_eq!(d["latest"]["result"], "unknown");
    assert_eq!(d["latest"]["issues"][0]["code"], "invalid_domain");
    // One check at a time, not more often than every 1.5 s.
    let r = call(&app, "POST", &check, c, None, None).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{:?}", r.body);
    assert_eq!(r.body["error"]["code"], "busy");

    // A passed check of the current address makes the block ready.
    let r = call(
        &app,
        "PUT",
        &profile,
        c,
        Some(json!({"website": "pizza.ru"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let t = site_check::target("pizza.ru").unwrap();
    let now = chrono::Utc::now();
    let chains = site_check::entry_urls(&t)
        .iter()
        .map(|u| {
            let mut c = site_check::Chain::new(u);
            c.result = site_check::Verdict::Passed;
            c.final_url = Some(t.url.clone());
            c.code = Some(200);
            c
        })
        .collect();
    let o = site_check::finish(&t, chains, 5, now, now);
    let pid: uuid::Uuid = project.parse().unwrap();
    guru_db::site_checks::insert(
        &pool,
        pid,
        &o.target,
        "passed",
        now,
        &serde_json::to_value(&o).unwrap(),
    )
    .await
    .unwrap();
    let r = call(&app, "GET", &base, c, None, None).await;
    let d = &r.body["domain"];
    assert_eq!(d["address"], "pizza.ru");
    assert_eq!(d["status"], "ready");
    assert_eq!(d["current"], true);
    assert_eq!(d["history_count"], 2);
    assert_eq!(d["history"][1]["observation"]["result"], "unknown");

    // Another organization can neither read nor run it.
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "POST", &check, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_direct_review(pool: PgPool) {
    let app = yandex_app(pool.clone(), "http://127.0.0.1:1");
    let (cookie, project) = yandex_project(&app, "owner@example.com", "https://shop.ru").await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");
    let step = |s: &str| format!("{base}/services/company-yandex-direct/steps/{s}");
    let direct = |body: &Value| {
        body["services"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "company-yandex-direct")
            .unwrap()
            .clone()
    };

    let r = call(&app, "GET", &base, c, None, None).await;
    let d = direct(&r.body);
    assert_eq!(d["title"], "Яндекс Директ · кабинет");
    assert_eq!(d["status"], "not_started");
    assert_eq!(d["sections"][0]["title"], "Создание и настройка кабинета");
    let s11 = &d["sections"][0]["steps"][0];
    assert_eq!(s11["review"], "three");
    assert_eq!(s11["markdown"], true);
    let r = call(
        &app,
        "GET",
        "/api/traffic-readiness/guides/company-yandex-direct/s11",
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert!(r.body["markdown"].as_str().unwrap().contains("[[project]]"));
    let r = call(
        &app,
        "GET",
        "/api/traffic-readiness/guides/company-ga4/account",
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "GET",
        "/api/traffic-readiness/guides/company-yandex-direct/s11",
        None,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);

    // The existing 1.1 manual fallback remains available. A project mark cannot confirm personal access.
    let mark = |s: &str, result: Value| {
        let (app, url) = (&app, step(s));
        async move { call(app, "PUT", &url, c, Some(json!({ "result": result })), None).await }
    };
    let r = mark("s11", json!("review")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let d = direct(&r.body);
    assert_eq!(d["sections"][0]["steps"][0]["state"], "review");
    assert_eq!(d["status"], "in_progress");
    let d = direct(&mark("s11", json!("done")).await.body);
    assert_eq!(
        (d["status"].as_str(), d["done"].as_u64()),
        (Some("in_progress"), Some(1))
    );
    let d = direct(&mark("s12", json!("done")).await.body);
    assert_eq!(d["sections"][0]["steps"][1]["state"], "needs_check");

    // Both results come from saved Passport evidence without calling the provider.
    let pid: uuid::Uuid = project.parse().unwrap();
    sqlx::query(
        "insert into oauth_accounts
         (id, project_id, source, connected_by, client_id, account_id, representative, scopes,
          access_token, refresh_token, expires_at, resource_id, resource_target, access, checked_at)
         select $1, $2, 'direct', id, 'test-client', '7', 'READONLY', 'direct:api',
                ''::bytea, ''::bytea, now(), '77', 'https://shop.ru/', 'available', now()
         from users where email = 'owner@example.com'",
    )
    .bind(uuid::Uuid::new_v4())
    .bind(pid)
    .execute(&pool)
    .await
    .unwrap();
    let r = call(&app, "GET", &base, c, None, None).await;
    let d = direct(&r.body);
    assert_eq!(d["status"], "ready");
    assert_eq!(d["done"], 2);
    assert_eq!(r.body["direct_passport"]["cabinet_id"], "77");
    assert_eq!(r.body["direct_passport"]["personal_role"], "READONLY");
    sqlx::query("update oauth_accounts set connected_by = null where project_id = $1")
        .bind(pid)
        .execute(&pool)
        .await
        .unwrap();
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(direct(&r.body)["done"], 1);
    assert_eq!(r.body["direct_passport"]["personal"], "other_user");
    assert!(r.body["direct_passport"]["personal_role"].is_null());

    // «Требует проверки» exists only on review steps.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/services/company-ga4/steps/account"),
        c,
        Some(json!({"result": "review"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);

    // Gate 0 «Яндекс Директ» not needed.
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/marketing-system"),
        c,
        Some(json!({"platform": {}, "infra": [{"key": "yandex-direct", "status": "not_needed"}], "channels": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let d = direct(&r.body);
    assert_eq!(d["status"], "not_needed");
    assert_eq!(d["not_needed_reason"], "Не требуется");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_vk(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");
    let service = |body: &Value, id: &str| {
        body["services"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id)
            .unwrap()
            .clone()
    };
    let mark = |s: &str, step: &str, result: Value| {
        let (app, url) = (&app, format!("{base}/services/{s}/steps/{step}"));
        async move { call(app, "PUT", &url, c, Some(json!({ "result": result })), None).await }
    };

    // Two services in five sections each, 10 + 16 steps, every step reviewed three ways.
    let r = call(&app, "GET", &base, c, None, None).await;
    let community = service(&r.body, "company-vk");
    let ads = service(&r.body, "company-vk-ads");
    assert_eq!(
        (community["total"].as_u64(), ads["total"].as_u64()),
        (Some(10), Some(16))
    );
    assert_eq!(community["service_url"], "https://vk.ru/");
    assert_eq!(ads["service_url"], "");
    assert_eq!(community["sections"].as_array().unwrap().len(), 5);
    assert_eq!(ads["sections"][2]["title"], "Пиксель сайта");
    assert_eq!(community["sections"][0]["steps"][0]["review"], "three");
    assert_eq!(community["sections"][0]["steps"][0]["markdown"], true);
    assert_eq!(community["sections"][3]["steps"][0]["optional"], true);

    // «Требует проверки» keeps the section «В работе» (legacy `g2VkSectionStatus`), «Проблема» wins.
    let r = mark("company-vk", "s11", json!("review")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let v = service(&r.body, "company-vk");
    assert_eq!(v["sections"][0]["status"], "in_progress");
    assert_eq!(v["status"], "in_progress");
    let r = mark("company-vk", "s21", json!("not_needed")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    // «Не требуется» on messages waits for the community (legacy `g2VkStepStatus`).
    let r = mark("company-vk", "s32", json!("not_needed")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        service(&r.body, "company-vk")["sections"][3]["status"],
        "in_progress"
    );
    let r = mark("company-vk", "s11", json!("done")).await;
    assert_eq!(
        service(&r.body, "company-vk")["sections"][3]["status"],
        "not_needed"
    );
    let r = mark("company-vk-ads", "ads_pixel_v2", json!("failed")).await;
    assert_eq!(service(&r.body, "company-vk-ads")["status"], "problem");

    // The verbatim guide is served on demand.
    let r = call(
        &app,
        "GET",
        "/api/traffic-readiness/guides/company-vk-ads/ads_result_v3",
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert!(r.body["markdown"].as_str().unwrap().contains("[[project]]"));

    // Values: «Готово» on the cabinet needs a numeric ID, the next steps the ones before them.
    let step = |body: &Value, s: &str, id: &str| {
        service(body, s)["sections"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|x| x["steps"].as_array().unwrap().clone())
            .find(|x| x["id"] == id)
            .unwrap()
    };
    let r = mark("company-vk-ads", "ads_cabinet_id_v2", json!("done")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let values = |body: Value| {
        let (app, url) = (&app, format!("{base}/vk"));
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    let r = values(json!({"vk_account": " 123 ", "pixel_id": "456"})).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["vk"]["vk_account"], "123");
    assert_eq!(
        step(&r.body, "company-vk-ads", "ads_cabinet_id_v2")["vk_field"],
        "vk_account"
    );
    assert_eq!(
        step(&r.body, "company-vk-ads", "ads_pixel_v2")["vk_field"],
        "pixel_id"
    );
    let r = mark("company-vk-ads", "ads_rights_v2", json!("done")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = mark("company-vk-ads", "ads_cabinet_id_v2", json!("done")).await;
    assert_eq!(
        step(&r.body, "company-vk-ads", "ads_cabinet_id_v2")["state"],
        "ready"
    );
    let r = mark("company-vk-ads", "ads_rights_v2", json!("done")).await;
    assert_eq!(
        step(&r.body, "company-vk-ads", "ads_rights_v2")["state"],
        "ready"
    );
    // Another cabinet: the confirmations made for the old one wait for a new check.
    let r = values(json!({"vk_account": "124", "pixel_id": "456"})).await;
    assert_eq!(
        step(&r.body, "company-vk-ads", "ads_cabinet_id_v2")["state"],
        "recheck"
    );
    assert_eq!(
        step(&r.body, "company-vk-ads", "ads_rights_v2")["state"],
        "recheck"
    );

    // The catalog: 5.2 waits for 5.1; «Не требуется» with a reason takes the section along.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        step(&r.body, "company-vk", "sync_goods")["hint"],
        "Сначала отметьте шаг 5.1."
    );
    let r = mark("company-vk", "sync_goods", json!("done")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = values(json!({"vk_account": "124", "catalog_use": "no"})).await;
    assert_eq!(step(&r.body, "company-vk", "sync_ready")["state"], "review");
    let r = values(
        json!({"vk_account": "124", "catalog_use": "no", "catalog_reason": "Только услуги"}),
    )
    .await;
    assert_eq!(
        service(&r.body, "company-vk")["sections"][4]["status"],
        "not_needed"
    );
    // «Готово» on 5.4 without a decision means the catalog is needed.
    values(json!({"vk_account": "124"})).await;
    let r = mark("company-vk", "sync_ready", json!("done")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["vk"]["catalog_use"], "yes");
    assert_eq!(step(&r.body, "company-vk", "sync_ready")["state"], "ready");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_metrika(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");
    let metrika = |body: &Value| {
        body["services"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "company-yandex-metrika")
            .unwrap()
            .clone()
    };
    let mark = |s: &str, result: Value| {
        let (app, url) = (
            &app,
            format!("{base}/services/company-yandex-metrika/steps/{s}"),
        );
        async move { call(app, "PUT", &url, c, Some(json!({ "result": result })), None).await }
    };

    let r = call(&app, "GET", &base, c, None, None).await;
    let m = metrika(&r.body);
    assert_eq!(m["status"], "not_started");
    assert_eq!(m["count_sections"], true);
    assert_eq!(m["open_label"], "Открыть Метрику ↗");
    assert_eq!(
        (m["sections_ready"].as_u64(), m["sections_total"].as_u64()),
        (Some(0), Some(4))
    );
    let sections = m["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 4);
    assert_eq!(sections[0]["title"], "Подключение счётчика");
    assert_eq!(
        sections[0]["purpose"],
        "Найти счётчик, установить его и подтвердить передачу визитов."
    );
    assert_eq!(sections[0]["steps"][0]["review"], "confirm");
    assert_eq!(sections[0]["steps"][0]["site_context"], true);
    assert_eq!(sections[2]["subsections"].as_array().unwrap().len(), 3);
    assert_eq!(sections[2]["subsections"][1]["first_step"], "s321");
    let s311 = &sections[2]["steps"][0];
    assert_eq!(
        (s311["number"].as_str(), s311["optional"].as_bool()),
        (Some("3.1.1"), Some(false))
    );
    assert_eq!(sections[2]["steps"][1]["optional"], true);

    // «Требует проверки» exists only on the verbatim steps, «Не требуется» only on optional ones.
    let r = mark("s11", json!("review")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = mark("s311", json!("not_needed")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);

    // «Требует проверки» makes the section and the block «Требует повторной проверки».
    let r = mark("s312", json!("review")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let m = metrika(&r.body);
    assert_eq!(m["sections"][2]["status"], "recheck");
    assert_eq!(m["status"], "recheck");

    // Section 4 «Не требуется» entirely: the header counts it apart.
    mark("s4content", json!("not_needed")).await;
    let r = mark("s4tags", json!("not_needed")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let m = metrika(&r.body);
    assert_eq!(m["sections"][3]["status"], "not_needed");
    assert_eq!(m["sections"][3]["total"], 0);
    assert_eq!(
        (
            m["sections_total"].as_u64(),
            m["sections_not_needed"].as_u64()
        ),
        (Some(3), Some(1))
    );

    // The values saved with the steps: a value without a confirmation needs a recheck.
    let save = |body: Value| {
        let (app, url) = (&app, format!("{base}/metrika"));
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    let r = save(json!({"counter_id": " 12345 ", "automatic_goals": "yes"})).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["metrika"]["counter_id"], "12345");
    assert_eq!(r.body["metrika"]["webvisor"], Value::Null);
    let m = metrika(&r.body);
    assert_eq!(m["sections"][0]["steps"][1]["field"], "counter_id");
    assert_eq!(m["sections"][0]["steps"][1]["state"], "recheck");
    assert_eq!(m["sections"][0]["steps"][0]["field"], Value::Null);
    let r = save(json!({"counter_id": "1".repeat(41)})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = save(json!({"filter_mode": "nope"})).await;
    assert!(r.status.is_client_error(), "{:?}", r.body);

    // All of section 1 confirmed: ready, the block in progress.
    for s in ["s11", "s12", "s13", "s14"] {
        mark(s, json!("done")).await;
    }
    mark("s312", Value::Null).await;
    let r = mark("s21", json!("failed")).await;
    let m = metrika(&r.body);
    assert_eq!(
        (
            m["sections"][0]["status"].as_str(),
            m["sections"][0]["done"].as_u64()
        ),
        (Some("ready"), Some(4))
    );
    assert_eq!(m["sections_ready"], 1);
    assert_eq!(m["status"], "problem");

    // Another counter: the confirmations that depend on it need a recheck; 2.3 confirmed without its value is
    // «В работе».
    let r = save(json!({"counter_id": "777", "automatic_goals": "yes"})).await;
    let m = metrika(&r.body);
    let states: Vec<&str> = m["sections"][0]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["state"].as_str().unwrap())
        .collect();
    assert_eq!(states, ["ready", "recheck", "recheck", "recheck"]);
    assert_eq!(m["sections"][0]["status"], "recheck");
    // «Подтвердить сверку» needs the step value; 1.4 records the counter check, a new counter ID clears it.
    let r = mark("s23", json!("done")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    assert_eq!(r.body["metrika"]["counter_check"], Value::Null);
    let r = mark("s14", json!("done")).await;
    assert_eq!(r.body["metrika"]["counter_check"], "found");
    assert_eq!(
        metrika(&r.body)["sections"][0]["steps"][3]["state"],
        "ready"
    );
    let r = mark("s14", json!("failed")).await;
    assert_eq!(r.body["metrika"]["counter_check"], "not_found");
    let r = save(json!({"counter_id": "778", "automatic_goals": "yes", "counter_check": "found"}))
        .await;
    assert_eq!(r.body["metrika"]["counter_check"], Value::Null);
    let r = save(json!({"counter_id": "778", "automatic_goals": "yes", "webvisor": "no"})).await;
    assert_eq!(
        metrika(&r.body)["sections"][1]["steps"][2]["state"],
        "recheck"
    );
    let r = mark("s23", json!("done")).await;
    assert_eq!(
        metrika(&r.body)["sections"][1]["steps"][2]["state"],
        "ready"
    );
    let other = register(&app, "other@example.com").await;
    let r = call(
        &app,
        "PUT",
        &format!("{base}/metrika"),
        Some(other.as_str()),
        Some(json!({})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    let r = call(
        &app,
        "GET",
        "/api/traffic-readiness/guides/company-yandex-metrika/s311",
        c,
        None,
        None,
    )
    .await;
    assert!(
        r.body["markdown"]
            .as_str()
            .unwrap()
            .starts_with("# 3.1.1. Оформленный заказ")
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_legal(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");
    let step = |body: &Value, id: &str| {
        body["legal"]["sections"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["steps"].as_array().unwrap().clone())
            .find(|s| s["id"] == id)
    };
    let mark = |id: &str, result: Value| {
        let (app, url) = (&app, format!("{base}/legal/steps/{id}"));
        async move { call(app, "PUT", &url, c, Some(json!({ "result": result })), None).await }
    };

    // Russia until confirmed; Gate 0 «Условия проекта» still open.
    let r = call(&app, "GET", &base, c, None, None).await;
    let l = &r.body["legal"];
    assert_eq!(l["jurisdictions"], json!(["ru"]));
    assert_eq!(l["explicit"], false);
    assert_eq!(l["pending_question"], "processes_personal_data");
    assert_eq!(l["policy_missing"], true);
    let titles: Vec<&str> = l["sections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["title"].as_str().unwrap())
        .collect();
    assert_eq!(
        titles,
        [
            "Применимое законодательство",
            "Защита сайта",
            "Документы и сведения",
            "Обязанности по закону",
            "Проверка формы"
        ]
    );
    assert_eq!(step(&r.body, "policy").unwrap()["state"], "needs_check");
    assert!(step(&r.body, "legal_eu_processors").is_none());
    let privacy = step(&r.body, "legal_privacy").unwrap();
    assert_eq!(privacy["page"]["state"], "no_url");
    assert_eq!(privacy["gate1_card"], "privacy");
    assert!(step(&r.body, "legal_rkn").unwrap()["gate1_card"].is_null());
    assert_eq!(privacy["requirements"][0]["jurisdiction"], "ru");

    // The choice adds the EU duties.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/legal/scope"),
        c,
        Some(json!({"jurisdictions": ["eu", "ru"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["legal"]["jurisdictions"], json!(["ru", "eu"]));
    assert_eq!(r.body["legal"]["explicit"], true);
    assert!(step(&r.body, "legal_eu_processors").is_some());
    let r = call(
        &app,
        "PUT",
        &format!("{base}/legal/scope"),
        c,
        Some(json!({"jurisdictions": []})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // A document without a URL cannot be confirmed; a duty can.
    let r = mark("legal_privacy", json!("done")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = mark("legal_rkn", json!("done")).await;
    assert_eq!(step(&r.body, "legal_rkn").unwrap()["state"], "ready");
    let r = mark("https", json!("done")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = mark("nope", json!("done")).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // With the Gate 0 URL on another domain the policy is confirmed by hand for that URL.
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/marketing-system"),
        c,
        Some(json!({"platform": {"fixed": {"privacy": "https://docs.example/privacy"}}, "infra": [], "channels": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        step(&r.body, "legal_privacy").unwrap()["page"]["state"],
        "other_host"
    );
    assert_eq!(step(&r.body, "policy").unwrap()["state"], "not_started");
    let r = mark("legal_privacy", json!("done")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let p = step(&r.body, "legal_privacy").unwrap();
    assert_eq!(
        (p["state"].as_str(), p["page"]["manual"].as_bool()),
        (Some("ready"), Some(true))
    );

    // «Не работает» is a problem of the block.
    let r = mark("test", json!("failed")).await;
    assert_eq!(r.body["legal"]["status"], "problem");

    // «Проверить страницы»: nothing on the site of a passport website yet.
    let check = format!("{base}/legal/check");
    let r = call(&app, "POST", &check, c, None, None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        c,
        Some(json!({"website": "guru-test.example"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/marketing-system"),
        c,
        Some(json!({"platform": {"fixed": {"privacy": "https://guru-test.example/privacy#top"}}, "infra": [], "channels": []})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["legal"]["can_check"], true);
    assert!(r.body["legal"]["checked_at"].is_null());
    let p = &step(&r.body, "legal_privacy").unwrap()["page"];
    assert_eq!(p["state"], "unchecked");
    assert_eq!(p["same_host"], true);
    assert!(p["check"].is_null());
    assert!(p["markers"].as_array().unwrap().contains(&json!("pd")));
    // The reserved name has no answer: the page is kept as «не получен», not as a failure of the request.
    let r = call(&app, "POST", &check, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert!(r.body["legal"]["checked_at"].is_string());
    let p = &step(&r.body, "legal_privacy").unwrap()["page"];
    assert_eq!(p["state"], "no_answer");
    assert_eq!(p["check"]["available"], false);
    assert!(p["check"]["code"].is_null());
    assert_eq!(p["found"], json!([]));
    // One check at a time, not more often than every 1.5 s.
    let r = call(&app, "POST", &check, c, None, None).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{:?}", r.body);
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "POST", &check, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "POST", &check, None, None, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_product_services(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{p}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let category = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(json!({"name": "Маргарита", "primary_category_id": category, "additional_category_ids": []})),
        None,
    )
    .await;
    let product = r.body["id"].as_str().unwrap().to_owned();
    let base = format!("{p}/products/{product}/traffic-readiness");
    let svc = |body: &Value, id: &str| {
        body["services"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id)
            .unwrap()
            .clone()
    };
    let mark = |s: &str, step: &str, done: bool| {
        let (app, url) = (&app, format!("{base}/services/{s}/steps/{step}"));
        async move { call(app, "PUT", &url, c, Some(json!({ "done": done })), None).await }
    };

    // Nothing set: «URL не указан», nine and five steps, the technical checks cannot be confirmed.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        (
            r.body["url"].as_str(),
            r.body["ready"].as_u64(),
            r.body["total"].as_u64()
        ),
        (Some(""), Some(0), Some(6))
    );
    let landing = svc(&r.body, "product-landing");
    assert_eq!(
        (landing["total"].as_u64(), landing["status"].as_str()),
        (Some(9), Some("not_started"))
    );
    assert_eq!(landing["sections"][2]["title"], "Техническая проверка");
    assert_eq!(landing["sections"][2]["steps"][0]["can_mark"], false);
    assert_eq!(svc(&r.body, "product-lead")["total"], 5);
    let r = mark("product-landing", "meta", true).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    // A mark without a URL is saved but the URL step does not count.
    let r = mark("product-landing", "url", true).await;
    let landing = svc(&r.body, "product-landing");
    assert_eq!(landing["status"], "in_progress");
    assert_eq!(landing["sections"][0]["steps"][1]["marked"], true);
    assert_eq!(landing["sections"][0]["steps"][1]["ready"], false);
    assert_eq!(landing["done"], 0);

    // Gate 0 gives the product URL and the receiving system: the earlier mark is stale.
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(
            json!({"platform": {"products": {product.clone(): " https://shop.example/margarita "}},
            "infra": [{"key": "crm", "comment": "Битрикс24"}], "channels": []}),
        ),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        (r.body["url"].as_str(), r.body["crm"].as_str()),
        (Some("https://shop.example/margarita"), Some("Битрикс24"))
    );
    let landing = svc(&r.body, "product-landing");
    assert_eq!(landing["sections"][0]["steps"][1]["stale"], true);
    assert_eq!(landing["sections"][2]["steps"][0]["can_mark"], false);
    assert_eq!(
        landing["sections"][2]["steps"][1]["technical"]["action"]["href"],
        "https://shop.example/margarita"
    );
    for step in ["route", "url", "open", "mobile", "cta", "images", "cwv"] {
        mark("product-landing", step, true).await;
    }
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(svc(&r.body, "product-landing")["status"], "in_progress");
    assert_eq!(svc(&r.body, "product-landing")["done"], 7);
    assert_eq!(r.body["ready"], 0);
    for step in ["action", "meta"] {
        assert_eq!(
            mark("product-landing", step, true).await.status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    // Another route: the route-bound marks no longer count.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/services/product-landing/route"),
        c,
        Some(json!({"route": "messenger"})),
        None,
    )
    .await;
    let landing = svc(&r.body, "product-landing");
    assert_eq!(
        (
            landing["route"].as_str(),
            landing["status"].as_str(),
            landing["done"].as_u64()
        ),
        (Some("messenger"), Some("in_progress"), Some(2))
    );
    let r = call(
        &app,
        "PUT",
        &format!("{base}/services/product-lead/route"),
        c,
        Some(json!({"route": "website"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // The lead test: «Работает» needs every step; «Не работает» is a problem.
    let outcome = |o: &str| {
        let (app, url) = (&app, format!("{base}/services/product-lead/outcome"));
        let o = o.to_owned();
        async move { call(app, "PUT", &url, c, Some(json!({ "outcome": o })), None).await }
    };
    let r = outcome("passed").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = outcome("failed").await;
    let lead = svc(&r.body, "product-lead");
    assert_eq!(
        (
            lead["status"].as_str(),
            lead["outcome"]["current"].as_bool()
        ),
        (Some("problem"), Some(true))
    );
    for step in ["open", "action", "receive", "source", "compare"] {
        mark("product-lead", step, true).await;
    }
    let r = outcome("passed").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(svc(&r.body, "product-lead")["status"], "ready");
    let r = mark("product-lead", "compare", false).await;
    let lead = svc(&r.body, "product-lead");
    assert_eq!(
        (
            lead["status"].as_str(),
            lead["done"].as_u64(),
            lead["complete"].as_bool()
        ),
        (Some("in_progress"), Some(4), Some(false))
    );
    let r = call(
        &app,
        "PUT",
        &format!("{base}/services/product-landing/outcome"),
        c,
        Some(json!({"outcome": "failed"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Gate 0 «CRM» «Не работает» makes the test a problem; «Не требуется» drops it.
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(
            json!({"platform": {"products": {product.clone(): "https://shop.example/margarita"}},
            "infra": [{"key": "crm", "status": "broken", "comment": "Битрикс24"}], "channels": []}),
        ),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(svc(&r.body, "product-lead")["status"], "problem");
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(
            json!({"platform": {"products": {product.clone(): "https://shop.example/margarita"}},
            "infra": [{"key": "crm", "status": "not_needed"}], "channels": []}),
        ),
        Some("2"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(svc(&r.body, "product-lead")["status"], "not_needed");

    // Unknown ids, other users, no session.
    assert_eq!(
        mark("product-landing", "nope", true).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        mark("nope", "open", true).await.status,
        StatusCode::NOT_FOUND
    );
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "GET",
        &format!("{p}/products/{project}/traffic-readiness"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "GET", &base, None, None, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_product_direct_utm_uses_the_current_url(pool: PgPool) {
    let app = app(pool.clone(), true);
    let cookie = register(&app, "utm-owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(json!({"name": "Маргарита"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let product = r.body["id"].as_str().unwrap();
    let base = format!("{p}/products/{product}/traffic-readiness");
    let check = format!("{base}/yandex/direct-utm-check");
    let platform = |url: &str, version: &str| {
        let body = json!({"platform": {"products": {product: url}}, "infra": [], "channels": []});
        let (app, path, version) = (&app, format!("{p}/marketing-system"), version.to_owned());
        async move { call(app, "PUT", &path, c, Some(body), Some(&version)).await }
    };
    assert_eq!(
        call(&app, "POST", &check, c, None, None).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // The .local name is rejected before the checker can resolve or request it.
    let url = "https://shop.local/margarita";
    assert_eq!(platform(url, "0").await.status, StatusCode::OK);
    let r = call(&app, "POST", &check, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let result = &r.body["yandex"]["direct_utm_check"];
    assert_eq!(result["product_url"], url);
    assert_eq!(result["result"], "unknown");
    assert_eq!(result["error"], "invalid_domain");
    assert_eq!(result["http_status"], Value::Null);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(&r.body["yandex"]["direct_utm_check"], result);

    // A passing technical result remains separate from the product's Direct review.
    let mut passed = result.clone();
    passed["result"] = json!("passed");
    passed["error"] = Value::Null;
    passed["http_status"] = json!(200);
    passed["utm_preserved"] = json!(true);
    passed["final_url"] = json!(format!("{url}?utm_source=guru_test"));
    guru_db::product_yandex::save_direct_utm_check(
        &pool,
        project.parse().unwrap(),
        product.parse().unwrap(),
        &passed,
    )
    .await
    .unwrap();
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["yandex"]["direct_utm_check"]["result"], "passed");
    let direct = r.body["yandex"]["services"]
        .as_array()
        .unwrap()
        .iter()
        .find(|service| service["id"] == "product-yandex-direct")
        .unwrap();
    assert_eq!(direct["steps"][0]["status"], "not_started");
    assert!(direct["steps"][0]["review"].is_null());

    assert_eq!(
        platform("https://shop.local/other", "1").await.status,
        StatusCode::OK
    );
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["yandex"]["direct_utm_check"], Value::Null);
    assert_eq!(r.body["yandex"]["ready"], 0);

    let other = register(&app, "utm-other@example.com").await;
    assert_eq!(
        call(&app, "POST", &check, Some(&other), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_product_reuses_the_exact_lead_metrika_proof(pool: PgPool) {
    let app = app(pool.clone(), true);
    let cookie = register(&app, "shared-lead-proof@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let root = format!("/api/projects/{project}");
    assert_eq!(
        call(
            &app,
            "PUT",
            &format!("{root}/profile"),
            c,
            Some(json!({"website":"https://shop.example/"})),
            Some("0")
        )
        .await
        .status,
        StatusCode::OK
    );
    let create = |name| {
        let app = &app;
        let path = format!("{root}/products");
        async move {
            let r = call(app, "POST", &path, c, Some(json!({"name":name})), None).await;
            assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
            r.body["id"].as_str().unwrap().to_owned()
        }
    };
    let product = create("Коза").await;
    let other = create("Шапка Коза").await;
    let landing = "https://shop.example/koza";
    let config = |url: &str, version: &'static str| {
        let app = &app;
        let path = format!("{root}/marketing-system");
        let body = json!({"platform":{"products":{product.clone():url,other.clone():landing}},
            "infra":[{"key":"crm","comment":"Tilda"}],"channels":[]});
        async move { call(app, "PUT", &path, c, Some(body), Some(version)).await }
    };
    assert_eq!(config(landing, "0").await.status, StatusCode::OK);
    let company = format!("{root}/traffic-readiness");
    let counter = |id: &'static str| {
        let app = &app;
        let path = format!("{company}/metrika");
        async move { call(app, "PUT", &path, c, Some(json!({"counter_id":id})), None).await }
    };
    assert_eq!(counter("123").await.status, StatusCode::OK);
    let verified = call(
        &app,
        "PUT",
        &format!("{company}/services/company-yandex-metrika/steps/s14"),
        c,
        Some(json!({"result":"done"})),
        None,
    )
    .await;
    assert_eq!(verified.body["metrika"]["counter_check"], "found");

    let project_id = project.parse().unwrap();
    let product_id = product.parse().unwrap();
    let other_id = other.parse().unwrap();
    let goal = |id: &str| guru_db::product_yandex::Goal {
        id: id.into(),
        name: "Оформить заказ".into(),
        counter: "123".into(),
    };
    for id in [product_id, other_id] {
        guru_db::product_yandex::save_goal(&pool, project_id, id, Some(&goal("42")))
            .await
            .unwrap();
        let base = format!("{root}/products/{id}/traffic-readiness");
        assert_eq!(
            call(
                &app,
                "PUT",
                &format!("{base}/yandex/values"),
                c,
                Some(json!({"main_action":"Заказ"})),
                None
            )
            .await
            .status,
            StatusCode::OK
        );
        for step in ["open", "action", "receive", "source", "compare"] {
            let r = call(
                &app,
                "PUT",
                &format!("{base}/services/product-lead/steps/{step}"),
                c,
                Some(json!({"done":true})),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        }
    }
    let base = format!("{root}/products/{product}/traffic-readiness");
    let result = format!("{base}/services/product-lead/outcome");
    let save = |body| {
        let app = &app;
        let result = &result;
        async move { call(app, "PUT", result, c, Some(body), None).await }
    };
    let read = || call(&app, "GET", &base, c, None, None);
    let step = |r: &Value, id: &str| {
        r["yandex"]["services"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "product-yandex-metrika")
            .unwrap()["steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|step| step["id"] == id)
            .unwrap()
            .clone()
    };

    let landing_action = |body: &Value| body["services"][0]["sections"][1]["steps"][2].clone();
    let general = save(json!({"outcome":"passed"})).await;
    assert_eq!(general.status, StatusCode::OK, "{:?}", general.body);
    assert_eq!(general.body["yandex"]["lead_passed"], true);
    assert_ne!(step(&general.body, "conversion")["status"], "ready");
    assert_eq!(landing_action(&general.body)["id"], "action");
    assert_eq!(landing_action(&general.body)["ready"], false);
    let binding = general.body["yandex"]["lead_metrika"]["binding"].clone();
    assert!(binding.is_string());
    let proof = |pageview| {
        json!({"outcome":"passed","metrika":{
            "binding":binding,"goal_reached":true,"pageview":pageview
        }})
    };
    let with_goal = save(proof(false)).await;
    assert_eq!(with_goal.status, StatusCode::OK, "{:?}", with_goal.body);
    assert_eq!(
        step(&with_goal.body, "conversion")["review"]["from_lead_test"],
        true
    );
    assert_ne!(step(&with_goal.body, "counter")["status"], "ready");
    assert_eq!(landing_action(&with_goal.body)["ready"], true);
    assert_eq!(landing_action(&with_goal.body)["marked"], false);
    assert_eq!(landing_action(&with_goal.body)["can_mark"], false);
    let with_view = save(proof(true)).await;
    assert_eq!(with_view.status, StatusCode::OK, "{:?}", with_view.body);
    let saved = read().await.body;
    for id in ["conversion", "counter"] {
        assert_eq!(step(&saved, id)["status"], "ready");
        assert_eq!(step(&saved, id)["review"]["from_lead_test"], true);
    }
    let outsider = call(
        &app,
        "GET",
        &format!("{root}/products/{other}/traffic-readiness"),
        c,
        None,
        None,
    )
    .await;
    assert_ne!(step(&outsider.body, "conversion")["status"], "ready");
    let passport = |id: &str| {
        let app = &app;
        let uri = format!("{root}/passport-metrics");
        let id = id.to_owned();
        async move {
            let response = call(app, "GET", &uri, c, None, None).await;
            let scope = response.body["scopes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|scope| scope["scope"] == id)
                .unwrap();
            scope["rows"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|row| {
                    matches!(
                        row["metric"].as_str(),
                        Some("target_visits" | "goal_reaches" | "metrika_conversion")
                    )
                })
                .map(|row| row["phase"].clone())
                .collect::<Vec<_>>()
        }
    };
    assert!(
        passport(&product)
            .await
            .iter()
            .all(|phase| phase != "no_goal")
    );
    assert!(
        passport(&other)
            .await
            .iter()
            .all(|phase| phase == "no_goal")
    );
    assert_eq!(landing_action(&outsider.body)["ready"], false);

    let saved_reviews: i64 =
        sqlx::query_scalar("select count(*) from product_yandex_reviews where product_id = $1")
            .bind(product_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(saved_reviews, 0);

    // An explicit separate manual conversion review is valid for exactly its sources,
    // even when the general lead outcome has no goal-attainment observation.
    let other_base = format!("{root}/products/{other}/traffic-readiness");
    let other_lead = call(
        &app,
        "PUT",
        &format!("{other_base}/services/product-lead/outcome"),
        c,
        Some(json!({"outcome":"passed"})),
        None,
    )
    .await;
    assert_ne!(step(&other_lead.body, "conversion")["status"], "ready");
    for id in ["counter", "goal", "conversion"] {
        let r = call(
            &app,
            "PUT",
            &format!("{other_base}/yandex/product-yandex-metrika/steps/{id}"),
            c,
            Some(json!({"result":"passed"})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let manual = call(&app, "GET", &other_base, c, None, None).await;
    assert_eq!(step(&manual.body, "conversion")["status"], "ready");
    assert_eq!(manual.body["yandex"]["lead_metrika"]["goal_reached"], false);
    assert!(step(&manual.body, "conversion")["review"]["from_lead_test"].is_null());
    assert!(
        passport(&other)
            .await
            .iter()
            .all(|phase| phase != "no_goal")
    );
    let message_path = format!("{root}/products/{other}/implementation/message/logic");
    let funnel_path = format!("{root}/forecast/products/{other}/funnel");
    let message = call(&app, "GET", &message_path, c, None, None).await;
    assert_eq!(message.status, StatusCode::OK, "{:?}", message.body);
    let fact = message.body["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == "metric_check")
        .unwrap();
    assert_eq!(fact["status"], "confirmed");
    assert!(
        fact["value"]
            .as_str()
            .unwrap()
            .contains("отдельной ручной сверкой")
    );
    let funnel = call(&app, "GET", &funnel_path, c, None, None).await;
    assert_eq!(funnel.status, StatusCode::OK, "{:?}", funnel.body);
    let metrika = |body: &Value| {
        body["stages"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|stage| stage["entries"].as_array().unwrap())
            .find(|entry| entry["source"] == "product_metrika")
            .unwrap()
            .clone()
    };
    assert_eq!(metrika(&funnel.body)["ready"], true);
    assert!(
        metrika(&funnel.body)["fact"]["items"][0]
            .as_str()
            .unwrap()
            .contains("отдельной ручной сверкой")
    );
    guru_db::product_yandex::save_goal(&pool, project_id, other_id, Some(&goal("43")))
        .await
        .unwrap();
    let changed = call(&app, "GET", &other_base, c, None, None).await;
    assert_ne!(step(&changed.body, "conversion")["status"], "ready");
    assert!(
        passport(&other)
            .await
            .iter()
            .all(|phase| phase == "no_goal")
    );
    let funnel = call(&app, "GET", &funnel_path, c, None, None).await;
    assert_eq!(metrika(&funnel.body)["ready"], false);
    assert!(metrika(&funnel.body)["fact"].is_null());
    assert_eq!(step(&read().await.body, "conversion")["status"], "ready");

    guru_db::product_yandex::save_goal(&pool, project_id, product_id, Some(&goal("43")))
        .await
        .unwrap();
    assert_ne!(step(&read().await.body, "conversion")["status"], "ready");
    assert_eq!(
        save(proof(true)).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    guru_db::product_yandex::save_goal(&pool, project_id, product_id, Some(&goal("42")))
        .await
        .unwrap();
    assert_eq!(counter("124").await.status, StatusCode::OK);
    assert_ne!(step(&read().await.body, "counter")["status"], "ready");
    assert_eq!(counter("123").await.status, StatusCode::OK);
    assert_eq!(
        call(
            &app,
            "PUT",
            &format!("{company}/services/company-yandex-metrika/steps/s14"),
            c,
            Some(json!({"result":"done"})),
            None
        )
        .await
        .status,
        StatusCode::OK
    );

    assert_eq!(
        config("https://shop.example/new-koza", "1").await.status,
        StatusCode::OK
    );
    let moved = read().await.body;
    assert_ne!(step(&moved, "conversion")["status"], "ready");
    assert_ne!(step(&moved, "counter")["status"], "ready");
    assert_eq!(landing_action(&moved)["ready"], false);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_product_yandex(pool: PgPool) {
    let app = app(pool.clone(), true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{p}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let category = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(json!({"name": "Маргарита", "primary_category_id": category, "additional_category_ids": []})),
        None,
    )
    .await;
    let product = r.body["id"].as_str().unwrap().to_owned();
    let base = format!("{p}/products/{product}/traffic-readiness");
    let svc = |body: &Value, id: &str| {
        body["yandex"]["services"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id)
            .unwrap()
            .clone()
    };
    let review = |s: &str, step: &str, result: &str| {
        let (app, url) = (&app, format!("{base}/yandex/{s}/steps/{step}"));
        let result = result.to_owned();
        async move { call(app, "PUT", &url, c, Some(json!({ "result": result })), None).await }
    };
    let values = |body: Value| {
        let (app, url) = (&app, format!("{base}/yandex/values"));
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    let platform = |infra: Value, version: &str| {
        let (app, url, product) = (&app, format!("{p}/marketing-system"), product.clone());
        let version = version.to_owned();
        async move {
            call(
                app,
                "PUT",
                &url,
                c,
                Some(json!({"platform": {"products": {product: "https://shop.example/margarita"}}, "infra": infra, "channels": []})),
                Some(version.as_str()),
            )
            .await
        }
    };

    // Three services, nothing can be confirmed yet.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let y = &r.body["yandex"];
    assert_eq!(
        (
            y["ready"].as_u64(),
            y["counted"].as_u64(),
            y["not_needed"].as_u64()
        ),
        (Some(0), Some(3), Some(0))
    );
    let m = svc(&r.body, "product-yandex-metrika");
    assert_eq!(
        (m["total"].as_u64(), m["status"].as_str()),
        (Some(3), Some("not_started"))
    );
    assert_eq!(m["steps"][0]["can_confirm"], false);
    assert_eq!(
        svc(&r.body, "product-yandex-direct")["extra_doc"]["label"],
        "Параметры URL"
    );
    assert_eq!(
        review("product-yandex-metrika", "counter", "passed")
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // The product URL, the company counter and its 1.4 check make the counter step confirmable.
    assert_eq!(platform(json!([]), "0").await.status, StatusCode::OK);
    let company = format!("{p}/traffic-readiness");
    call(
        &app,
        "PUT",
        &format!("{company}/metrika"),
        c,
        Some(json!({"counter_id": "123"})),
        None,
    )
    .await;
    let r = call(
        &app,
        "PUT",
        &format!("{company}/services/company-yandex-metrika/steps/s14"),
        c,
        Some(json!({"result": "done"})),
        None,
    )
    .await;
    assert_eq!(r.body["metrika"]["counter_check"], "found");
    let r = call(&app, "GET", &base, c, None, None).await;
    let m = svc(&r.body, "product-yandex-metrika");
    assert_eq!(
        (
            m["steps"][0]["status"].as_str(),
            m["steps"][0]["can_confirm"].as_bool()
        ),
        (Some("in_progress"), Some(true))
    );
    assert_eq!(r.body["yandex"]["counter_id"], "123");
    let r = review("product-yandex-metrika", "counter", "passed").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let m = svc(&r.body, "product-yandex-metrika");
    assert_eq!(
        (
            m["steps"][0]["status"].as_str(),
            m["done"].as_u64(),
            m["status"].as_str()
        ),
        (Some("ready"), Some(1), Some("in_progress"))
    );
    assert_eq!(m["steps"][0]["review"]["current"], true);
    // The goal steps need the company goal registry.
    assert_eq!(
        review("product-yandex-metrika", "goal", "passed")
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // Another counter: «Повторная сверка», the block «Требует внимания».
    call(
        &app,
        "PUT",
        &format!("{company}/metrika"),
        c,
        Some(json!({"counter_id": "124"})),
        None,
    )
    .await;
    let r = call(&app, "GET", &base, c, None, None).await;
    let m = svc(&r.body, "product-yandex-metrika");
    assert_eq!(
        (m["steps"][0]["status"].as_str(), m["status"].as_str()),
        (Some("recheck"), Some("recheck"))
    );
    assert_eq!(m["steps"][0]["review"]["current"], false);

    let landing_meta = |body: &Value| body["services"][0]["sections"][2]["steps"][0].clone();

    // The manual search-index note does not determine the technical Webmaster result.
    let r = values(json!({"indexed": "no", "checked_note": " 06.12 "})).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        svc(&r.body, "product-yandex-webmaster")["status"],
        "not_started"
    );
    assert_eq!(landing_meta(&r.body)["id"], "meta");
    assert_eq!(landing_meta(&r.body)["ready"], false);
    assert_eq!(r.body["yandex"]["checked_note"], "06.12");
    let r =
        values(json!({"indexed": "yes", "checked_note": "06.12", "main_action": "Заказ"})).await;
    assert_eq!(
        svc(&r.body, "product-yandex-webmaster")["status"],
        "not_started"
    );
    assert_eq!(
        review("product-yandex-webmaster", "indexing", "passed")
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let profile = call(
        &app,
        "PUT",
        &format!("{p}/profile"),
        c,
        Some(json!({"website": "https://shop.example"})),
        Some("0"),
    )
    .await;
    assert_eq!(profile.status, StatusCode::OK, "{:?}", profile.body);
    guru_db::product_yandex::save_webmaster_check(
        &pool,
        project.parse().unwrap(),
        product.parse().unwrap(),
        &json!({
            "target": "https://shop.example/",
            "checked_at": chrono::Utc::now(),
            "page": {
                "input": "https://shop.example/margarita",
                "url": "https://shop.example/margarita",
                "name": "", "code": 200, "available": true, "issues": [],
                "rule": "", "canonical": "", "result": "passed"
            }
        }),
    )
    .await
    .unwrap();
    let r = review("product-yandex-webmaster", "indexing", "passed").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(svc(&r.body, "product-yandex-webmaster")["status"], "ready");
    assert_eq!(landing_meta(&r.body)["ready"], true);
    assert_eq!(landing_meta(&r.body)["marked"], false);
    assert_eq!(landing_meta(&r.body)["can_mark"], false);
    assert_eq!(
        (r.body["yandex"]["ready"].as_u64(), r.body["ready"].as_u64()),
        (Some(1), Some(1))
    );
    for (checked_url, checked_at, verdict) in [
        ("https://shop.example/other", chrono::Utc::now(), "passed"),
        (
            "https://shop.example/margarita",
            chrono::Utc::now() - chrono::Duration::days(30),
            "passed",
        ),
        (
            "https://shop.example/margarita",
            chrono::Utc::now(),
            "failed",
        ),
    ] {
        guru_db::product_yandex::save_webmaster_check(
            &pool,
            project.parse().unwrap(),
            product.parse().unwrap(),
            &json!({
                "target": "https://shop.example/",
                "checked_at": checked_at,
                "page": {
                    "input": checked_url,
                    "url": checked_url,
                    "name": "", "code": 200, "available": true, "issues": [],
                    "rule": "", "canonical": "", "result": verdict
                }
            }),
        )
        .await
        .unwrap();
        let checked = call(&app, "GET", &base, c, None, None).await;
        assert_eq!(landing_meta(&checked.body)["ready"], false);
    }
    assert_eq!(
        values(json!({"main_action": "x".repeat(501)})).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Direct (issue #5): without the product goal «Подтвердить сверку» is refused and the hint names the goal.
    let r = call(&app, "GET", &base, c, None, None).await;
    let d = svc(&r.body, "product-yandex-direct");
    assert_eq!(
        (
            d["steps"][0]["status"].as_str(),
            d["steps"][0]["can_confirm"].as_bool()
        ),
        (Some("not_started"), Some(false))
    );
    assert_eq!(d["steps"][0]["missing"], json!(["goal"]));
    assert_eq!(
        review("product-yandex-direct", "readiness", "passed")
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // The goal saved in Метрика step 2 unlocks it; «Готово» survives a reload.
    let (project_id, product_id) = (
        uuid::Uuid::parse_str(&project).unwrap(),
        uuid::Uuid::parse_str(&product).unwrap(),
    );
    let goal = |id: &str| guru_db::product_yandex::Goal {
        id: id.to_owned(),
        name: "Оформить заказ".to_owned(),
        counter: "124".to_owned(),
    };
    guru_db::product_yandex::save_goal(&pool, project_id, product_id, Some(&goal("42")))
        .await
        .unwrap();
    let r = call(&app, "GET", &base, c, None, None).await;
    let d = svc(&r.body, "product-yandex-direct");
    assert_eq!(
        (
            d["steps"][0]["status"].as_str(),
            d["steps"][0]["can_confirm"].as_bool()
        ),
        (Some("in_progress"), Some(true))
    );
    assert_eq!(d["steps"][0]["missing"], json!([]));
    let r = review("product-yandex-direct", "readiness", "passed").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(svc(&r.body, "product-yandex-direct")["status"], "ready");
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(svc(&r.body, "product-yandex-direct")["status"], "ready");
    // Another goal asks for a recheck.
    guru_db::product_yandex::save_goal(&pool, project_id, product_id, Some(&goal("43")))
        .await
        .unwrap();
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(svc(&r.body, "product-yandex-direct")["status"], "recheck");

    // Direct: «Проблема» any time; Gate 0 «Яндекс Директ» «Не требуется» drops it.
    let r = review("product-yandex-direct", "readiness", "failed").await;
    assert_eq!(svc(&r.body, "product-yandex-direct")["status"], "problem");
    assert_eq!(r.body["yandex"]["direct_account"], "not_started");
    assert_eq!(
        platform(
            json!([{"key": "yandex-direct", "status": "not_needed"}]),
            "1"
        )
        .await
        .status,
        StatusCode::OK
    );
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        svc(&r.body, "product-yandex-direct")["status"],
        "not_needed"
    );
    assert_eq!(
        (
            r.body["yandex"]["counted"].as_u64(),
            r.body["yandex"]["not_needed"].as_u64()
        ),
        (Some(2), Some(1))
    );
    assert_eq!(
        review("product-yandex-direct", "readiness", "failed")
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Not a website route: the group does not apply.
    call(
        &app,
        "PUT",
        &format!("{base}/services/product-landing/route"),
        c,
        Some(json!({"route": "messenger"})),
        None,
    )
    .await;
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        (
            r.body["yandex"]["counted"].as_u64(),
            r.body["yandex"]["not_needed"].as_u64()
        ),
        (Some(0), Some(3))
    );

    assert_eq!(
        review("nope", "counter", "failed").await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        review("product-yandex-metrika", "nope", "failed")
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let other = register(&app, "other@example.com").await;
    let r = call(
        &app,
        "PUT",
        &format!("{base}/yandex/values"),
        Some(other.as_str()),
        Some(json!({})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn gate0_excludes_disabled_ads_across_gates_and_restores_vk(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}");
    let get = |suffix: String| {
        let (app, uri) = (&app, format!("{base}/{suffix}"));
        async move {
            let r = call(app, "GET", &uri, c, None, None).await;
            assert_eq!(r.status, StatusCode::OK, "{uri}: {:?}", r.body);
            r.body
        }
    };
    let mut products = Vec::new();
    for name in ["Коза", "Ёлка"] {
        let r = call(
            &app,
            "POST",
            &format!("{base}/products"),
            c,
            Some(json!({"name": name})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
        products.push(r.body["id"].as_str().unwrap().to_owned());
    }
    let r = call(
        &app,
        "PUT",
        &format!("{base}/traffic-readiness/vk"),
        c,
        Some(json!({"pixel_id": "777"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let select = |product: &str| {
        let (app, uri, product) = (
            &app,
            format!("{base}/product-selection"),
            product.to_owned(),
        );
        async move {
            let r = call(
                app,
                "PUT",
                &uri,
                c,
                Some(json!({"category_id": null, "uncategorized": true, "product_id": product})),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        }
    };
    select(&products[0]).await;
    let base_total = get(format!("products/{}/traffic-readiness", products[0])).await["total"]
        .as_u64()
        .unwrap();
    let before = get("sidebar".into()).await;
    let configure = |status: &str, version: &'static str| {
        let (app, uri) = (&app, format!("{base}/marketing-system"));
        let infra: Vec<_> = [
            "ga4",
            "calltracking",
            "search-console",
            "google-ads",
            "vk-ads",
            "meta-ads",
            "telegram-ads",
        ]
        .map(|key| json!({"key": key, "status": status}))
        .into();
        async move {
            let r = call(
                app,
                "PUT",
                &uri,
                c,
                Some(json!({
                    "platform": {}, "infra": infra,
                    "channels": [{"key": "vk", "status": "needs_improvement"}],
                })),
                Some(version),
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        }
    };
    configure("not_needed", "0").await;

    let readiness = get("traffic-readiness".into()).await;
    let related = readiness["related"]["company-leads"].as_array().unwrap();
    assert!(!related.iter().any(|r| r["source_label"] == "Коллтрекинг"));
    assert!(
        related
            .iter()
            .any(|r| r["source_label"] == "Уведомления о заявках")
    );
    let company = readiness["services"].as_array().unwrap();
    for id in [
        "company-ga4",
        "company-gsc",
        "company-google-ads",
        "company-vk-ads",
        "company-meta-ads",
        "company-telegram-ads",
    ] {
        let service = company.iter().find(|s| s["id"] == id).unwrap();
        assert_eq!(service["status"], "not_needed", "{id}");
        assert_eq!(service["total"], 0, "{id}");
        assert_eq!(service["done"], 0, "{id}");
    }
    assert!(
        company
            .iter()
            .any(|s| s["id"] == "company-vk" && s["status"] != "not_needed")
    );

    for pid in &products {
        select(pid).await;
        let sidebar = get("sidebar".into()).await;
        assert_eq!(sidebar[1], before[1]);
        assert_eq!(
            sidebar[2]["blocks"].as_u64().unwrap() + 6,
            before[2]["blocks"]
        );
        assert!(
            sidebar[3]["blocks"].as_u64().unwrap() + 2 <= before[3]["blocks"].as_u64().unwrap()
        );
        assert_eq!(sidebar[4]["blocks"], before[4]["blocks"]);
        let paid = get(format!("products/{pid}/implementation/paid-tools")).await;
        let channels = paid["channels"].as_array().unwrap();
        for (key, status) in [
            ("vk-target", json!("not_needed")),
            ("direct-search", Value::Null),
            ("direct-rsya", Value::Null),
        ] {
            assert_eq!(
                channels.iter().find(|ch| ch["key"] == key).unwrap()["status"],
                status
            );
        }
        let product = get(format!("products/{pid}/traffic-readiness")).await;
        assert_eq!(product["total"], base_total - 1);
        assert!(
            product["services"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == "product-vk" && s["status"] == "not_needed")
        );

        let navigator = get(format!("navigator?product_id={pid}")).await;
        let keys: Vec<_> = navigator["directions"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|d| d["goals"].as_array().unwrap())
            .map(|g| g["key"].as_str().unwrap())
            .collect();
        for key in ["vkads", "tgads", "meta", "gsearch", "display", "gsc"] {
            assert!(!keys.contains(&key), "{key}");
        }
        for key in ["vksmm", "direct", "rsya"] {
            assert!(keys.contains(&key), "{key}");
        }
        let missing = navigator["missing"].as_array().unwrap();
        for key in ["product-vk", "vk-target", "vk-retargeting"] {
            assert!(!missing.iter().any(|item| item["key"] == key), "{key}");
        }
    }

    configure("works", "1").await;
    select(&products[0]).await;
    let reopened = get("sidebar".into()).await;
    assert_eq!(reopened[2]["blocks"], before[2]["blocks"]);
    assert_eq!(reopened[3]["blocks"], before[3]["blocks"]);
    for pid in products {
        let product = get(format!("products/{pid}/traffic-readiness")).await;
        assert_eq!(product["pixel_id"], "777");
        assert!(
            product["services"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == "product-vk" && s["status"] != "not_needed")
        );
        let paid = get(format!("products/{pid}/implementation/paid-tools")).await;
        let vk = paid["channels"]
            .as_array()
            .unwrap()
            .iter()
            .find(|ch| ch["key"] == "vk-target")
            .unwrap();
        assert_eq!(vk["status"], Value::Null);
    }
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_product_vk(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{p}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let category = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(json!({"name": "Маргарита", "primary_category_id": category, "additional_category_ids": []})),
        None,
    )
    .await;
    let product = r.body["id"].as_str().unwrap().to_owned();
    let base = format!("{p}/products/{product}/traffic-readiness");
    let vk = |body: &Value| {
        body["services"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "product-vk")
            .unwrap()
            .clone()
    };
    let put = |path: String, body: Value| {
        let app = &app;
        async move { call(app, "PUT", &path, c, Some(body), None).await }
    };

    // Four sections, five steps; the pixel comes from the company «VK» group.
    let r = put(
        format!("{p}/traffic-readiness/vk"),
        json!({"pixel_id": "777"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let v = vk(&r.body);
    assert_eq!(v["status"], "not_started");
    assert_eq!(v["sections"].as_array().unwrap().len(), 4);
    assert_eq!(v["sections"][0]["title"], "1. Общий пиксель компании");
    assert_eq!(
        v["sections"][0]["steps"][0]["title"],
        "Сверьте пиксель компании"
    );
    assert_eq!(v["sections"][0]["steps"][0]["extra"], "pixel");
    assert_eq!(r.body["pixel_id"], "777");

    // Every step marked: the event step waits for «Событие VK».
    for step in ["inherit", "event", "install", "test", "report"] {
        let r = put(
            format!("{base}/services/product-vk/steps/{step}"),
            json!({"done": true}),
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(&app, "GET", &base, c, None, None).await;
    let v = vk(&r.body);
    assert_eq!(
        (v["status"].as_str(), v["done"].as_u64()),
        (Some("in_progress"), Some(4))
    );
    let r = put(
        format!("{base}/services/product-vk/event"),
        json!({"event": " Lead "}),
    )
    .await;
    assert_eq!(r.body["vk_event"], "Lead");
    let v = vk(&r.body);
    assert_eq!(v["done"], 5);
    // «Работает» needs the company «VK Реклама и пиксель» ready.
    assert_eq!(v["complete"], false);
    let r = put(
        format!("{base}/services/product-vk/outcome"),
        json!({"outcome": "passed"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = put(
        format!("{base}/services/product-vk/outcome"),
        json!({"outcome": "failed"}),
    )
    .await;
    assert_eq!(vk(&r.body)["status"], "problem");
    // Another event: the result belongs to the old one.
    let r = put(
        format!("{base}/services/product-vk/event"),
        json!({"event": "Purchase"}),
    )
    .await;
    let v = vk(&r.body);
    assert_eq!(
        (v["status"].as_str(), v["outcome"]["current"].as_bool()),
        (Some("in_progress"), Some(false))
    );

    // Gate 0 «VK Ads» not needed.
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": {}, "infra": [{"key": "vk-ads", "status": "not_needed"}], "channels": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(vk(&r.body)["status"], "not_needed");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_webmaster_refresh_preserves_facts_and_scopes_page_errors(pool: PgPool) {
    use chrono::{Days, Utc};
    use guru_db::{oauth_accounts, users};
    use guru_domain::{passport_metrics::control_day, yandex::Source};
    use guru_http::jobs::passport_fetch::{PassportFetch, WEBMASTER};
    use guru_integrations::secrets::{TokenCipher, aad};
    use guru_jobs::{Handler, Outcome};
    use std::{
        sync::atomic::{AtomicBool, Ordering},
        time::Duration,
    };
    use uuid::Uuid;
    use wiremock::{
        Mock, MockServer, Request, ResponseTemplate,
        matchers::{method, path},
    };

    let stub = MockServer::start().await;
    let state = yandex_state(pool.clone(), &stub.uri(), Vec::new());
    let app = guru_http::router(state.clone());
    let (cookie, project) =
        yandex_project(&app, "wm-passport@example.test", "https://shop.example").await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let project_id = Uuid::parse_str(&project).unwrap();
    let user = users::find_by_email(&pool, "wm-passport@example.test")
        .await
        .unwrap()
        .unwrap()
        .id;
    let create = |path: &str, body| {
        let endpoint = format!("{p}/{path}");
        let app = &app;
        async move {
            let response = call(app, "POST", &endpoint, c, Some(body), None).await;
            assert_eq!(response.status, StatusCode::CREATED, "{:?}", response.body);
            response.body["id"].as_str().unwrap().to_owned()
        }
    };
    let category = create("categories", json!({"name":"Шапки"})).await;
    let goods = create(
        "products",
        json!({"name":"Коза","continuum":"pure_product"}),
    )
    .await;
    let service = create(
        "products",
        json!({"name":"Ремонт","continuum":"pure_service"}),
    )
    .await;
    let saved = call(&app, "PUT", &format!("{p}/marketing-system"), c, Some(json!({
        "platform":{
            "categories":{(category.clone()):"https://shop.example/catalog"},
            "products":{(goods.clone()):"https://shop.example/koza",(service.clone()):"https://shop.example/service"}
        }, "infra":[], "channels":[]
    })), Some("0")).await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);

    let now = control_day(Utc::now());
    let date = |days| (now - Days::new(days)).to_string();
    let period_url = format!("{p}/passport-metrics/period");
    for scope in [
        String::new(),
        format!("category:{category}"),
        goods.clone(),
        service.clone(),
    ] {
        for (key, value) in [("change", date(5)), ("duration", "7".into())] {
            let period = call(
                &app,
                "PUT",
                &period_url,
                c,
                Some(json!({ "scope": scope, "key": key, "value": value })),
                None,
            )
            .await;
            assert_eq!(period.status, StatusCode::OK, "{:?}", period.body);
        }
    }

    let grant = Uuid::new_v4();
    let cipher = TokenCipher::from_base64(YANDEX_KEY).unwrap();
    oauth_accounts::replace(
        &pool,
        &oauth_accounts::NewGrant {
            id: grant,
            project_id,
            connected_by: user,
            source: "webmaster",
            client_id: "test-client",
            account_id: "555",
            login: "owner",
            role: "",
            representative: "",
            scopes: "webmaster:hostinfo webmaster:verify",
            access_token: &cipher.seal("token", &aad(grant.as_bytes(), "access")),
            refresh_token: &cipher.seal("refresh", &aad(grant.as_bytes(), "refresh")),
            expires_at: Utc::now() + chrono::Duration::hours(1),
        },
    )
    .await
    .unwrap();
    oauth_accounts::bind_resource(
        &pool,
        grant,
        &oauth_accounts::Binding {
            resource_id: "https:shop.example:443",
            owner: "555",
            target: "https://shop.example/",
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let host = "/v4/user/555/hosts/https%3Ashop.example%3A443";
    let site_history: Vec<_> = (1..=12)
        .map(|d| json!({"date":date(d),"value":329}))
        .collect();
    let site_clicks: Vec<_> = (1..=12)
        .map(|d| json!({"date":date(d),"value":27}))
        .collect();
    Mock::given(method("GET"))
        .and(path(format!("{host}/search-queries/all/history")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "indicators":{"TOTAL_SHOWS":site_history,"TOTAL_CLICKS":site_clicks}
        })))
        .mount(&stub)
        .await;
    let broke = std::sync::Arc::new(AtomicBool::new(false));
    let provider_broke = broke.clone();
    let page_day = date(3);
    Mock::given(method("POST"))
        .and(path(format!("{host}/query-analytics/list")))
        .respond_with(move |request: &Request| {
            let body: Value = request.body_json().unwrap();
            let url = body["filters"]["text_filters"][0]["value"]
                .as_str()
                .unwrap();
            if body["text_indicator"] != "URL" {
                return ResponseTemplate::new(200)
                    .set_body_json(json!({"count":0,"text_indicator_to_statistics":[]}));
            }
            if url.ends_with("/koza") && provider_broke.load(Ordering::SeqCst) {
                return ResponseTemplate::new(503)
                    .set_body_json(json!({"error_code":"SERVICE_UNAVAILABLE"}));
            }
            if url.ends_with("/catalog") {
                return ResponseTemplate::new(404)
                    .set_body_json(json!({"error_code":"HOST_NOT_INDEXED"}));
            }
            let shows = if url.ends_with("/service") { 0 } else { 23 };
            ResponseTemplate::new(200).set_body_json(json!({
                "count":1,"text_indicator_to_statistics":[{
                    "text_indicator":{"type":"URL","value":url}, "statistics":[
                        {"date":page_day,"field":"IMPRESSIONS","value":shows},
                        {"date":page_day,"field":"CLICKS","value":0}
                    ]
                }]
            }))
        })
        .mount(&stub)
        .await;

    let base = format!("{p}/passport-metrics");
    let fetch_url = format!("{base}/fetch");
    let handler = PassportFetch {
        state,
        source: Source::Webmaster,
    };
    let refresh = || async {
        let response = call(
            &app,
            "POST",
            &fetch_url,
            c,
            Some(json!({"source":"webmaster"})),
            None,
        )
        .await;
        assert_eq!(response.status, StatusCode::ACCEPTED, "{:?}", response.body);
        let job = guru_jobs::claim(&pool, &[WEBMASTER.into()], Duration::from_secs(30))
            .await
            .unwrap()
            .unwrap();
        let Outcome::Done(result) = handler.run(&job).await.unwrap() else {
            panic!("refresh did not finish")
        };
        assert!(guru_jobs::finish(&pool, &job, &result).await.unwrap());
        let reply = call(&app, "GET", &base, c, None, None).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        reply.body
    };
    let organics = |view: &Value, scope: &str, field| {
        view["scopes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["scope"] == scope)
            .unwrap()[field]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["provider"] == "webmaster")
            .unwrap()
            .clone()
    };
    let before = refresh().await;
    let first_good = organics(&before, &goods, "source_coverage");
    let first_site = before["company"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["metric"] == "organic_clicks")
        .unwrap()["right"]["value"]
        .clone();
    assert_eq!(first_site, 108.0, "site clicks across four days");
    assert!(first_good["last_success_at"].is_string());
    assert_eq!(
        organics(&before, &format!("category:{category}"), "source_coverage")["attempt_issue"],
        "no_statistics"
    );
    assert_eq!(organics(&before, &service, "rows")["right"]["value"], 0.0);

    broke.store(true, Ordering::SeqCst);
    let partial = refresh().await;
    assert_eq!(partial["sources"]["webmaster_refresh"]["site"], "updated");
    assert_eq!(partial["sources"]["webmaster_refresh"]["pages"], "failed");
    assert_eq!(
        partial["sources"]["webmaster_refresh"]["page_issue"],
        "api_unavailable"
    );
    let failed = organics(&partial, &goods, "source_coverage");
    assert_eq!(failed["attempt_issue"], "api_unavailable");
    assert_ne!(failed["last_attempt_at"], first_good["last_attempt_at"]);
    assert_eq!(failed["last_success_at"], first_good["last_success_at"]);
    assert_eq!(failed["current_days"], first_good["current_days"]);
    assert_eq!(
        organics(&partial, &goods, "rows")["right"],
        organics(&before, &goods, "rows")["right"]
    );
    assert_eq!(
        organics(&partial, &format!("category:{category}"), "source_coverage")["attempt_issue"],
        "no_statistics"
    );
    assert!(organics(&partial, &service, "source_coverage")["attempt_issue"].is_null());
    assert_eq!(organics(&partial, &service, "rows")["right"]["value"], 0.0);
    assert_eq!(
        partial["company"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["metric"] == "organic_clicks")
            .unwrap()["right"]["value"],
        first_site
    );

    let moved = call(
        &app, "PUT", &format!("{p}/marketing-system"), c,
        Some(json!({
            "platform":{
                "categories":{(category.clone()):"https://shop.example/catalog"},
                "products":{(goods.clone()):"https://shop.example/koza?variant=other",(service.clone()):"https://shop.example/service"}
            }, "infra":[], "channels":[]
        })),
        Some("1"),
    ).await;
    assert_eq!(moved.status, StatusCode::OK, "{:?}", moved.body);
    let after_move = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        organics(&after_move.body, &goods, "source_coverage")["attempt_issue"],
        "page_organic_not_checked"
    );
    assert!(organics(&after_move.body, &goods, "rows")["right"].is_null());
    let restored = call(
        &app, "PUT", &format!("{p}/marketing-system"), c,
        Some(json!({
            "platform":{
                "categories":{(category.clone()):"https://shop.example/catalog"},
                "products":{(goods.clone()):"https://shop.example/koza",(service.clone()):"https://shop.example/service"}
            }, "infra":[], "channels":[]
        })),
        Some("2"),
    ).await;
    assert_eq!(restored.status, StatusCode::OK, "{:?}", restored.body);

    broke.store(false, Ordering::SeqCst);
    let recovered = refresh().await;
    assert_eq!(
        recovered["sources"]["webmaster_refresh"]["pages"],
        "updated"
    );
    let recovered_days = organics(&recovered, &goods, "source_coverage");
    assert!(recovered_days["attempt_issue"].is_null());
    assert_eq!(recovered_days["current_days"], first_good["current_days"]);
    assert_eq!(organics(&recovered, &goods, "rows")["right"]["value"], 23.0);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_metrics_periods(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let post = |path: &str, body: Value| {
        let (app, url) = (&app, format!("{p}/{path}"));
        async move { call(app, "POST", &url, c, Some(body), None).await }
    };
    let category = post("categories", json!({"name": "Пицца"})).await.body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let product = |name: &str| {
        post(
            "products",
            json!({"name": name, "primary_category_id": category, "additional_category_ids": []}),
        )
    };
    let first = product("Маргарита").await.body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let second = product("Пепперони").await.body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let base = format!("{p}/passport-metrics");

    // Nothing set: the company asks for the change date, no source is connected, no page URL is confirmed.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["company"]["timing"]["why"], "change");
    assert_eq!(
        r.body["sources"],
        json!({"site": "", "counter": "", "note": "no_site"})
    );
    assert_eq!(r.body["company"]["settings"]["duration"], "28");
    assert_eq!(r.body["company"]["rows"].as_array().unwrap().len(), 25);
    assert_eq!(r.body["company"]["rows"][0]["phase"], "not_connected");
    assert_eq!(r.body["company"]["rows"][16]["phase"], "no_goal");
    let scopes = r.body["scopes"].as_array().unwrap();
    assert_eq!(scopes.len(), 3);
    assert_eq!(scopes[0]["scope"], format!("category:{category}"));
    assert_eq!(scopes[1]["rows"][0]["phase"], "no_url");
    assert_eq!(scopes[1]["rows"].as_array().unwrap().len(), 30);

    // «Платформа» URLs on the site: a unique one is confirmed, a shared one is not.
    let r = call(
        &app,
        "PUT",
        &format!("{p}/profile"),
        c,
        Some(json!({"website": "https://shop.ru"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let platform = json!({
        "categories": {category.clone(): "https://shop.ru/pizza"},
        "products": {first.clone(): "https://shop.ru/margherita?utm_source=x", second.clone(): "https://shop.ru/pizza"},
    });
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": platform, "infra": [], "channels": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["sources"]["site"], "https://shop.ru");
    assert_eq!(r.body["sources"]["note"], "needs_account");
    let scopes = r.body["scopes"].as_array().unwrap();
    assert_eq!(scopes[0]["landing"]["shared"], true);
    assert_eq!(scopes[0]["rows"][0]["phase"], "shared_url");
    assert_eq!(
        scopes[1]["landing"],
        json!({"canonical": "https://shop.ru/margherita", "shared": false, "confirmed": true})
    );
    assert_eq!(scopes[1]["rows"][0]["phase"], "not_connected");
    assert_eq!(scopes[1]["rows"][14]["phase"], "product_leads");

    // A change date sets both starts; a moved start is kept until «Восстановить автоматические даты».
    let set = |scope: &str, key: &str, value: &str| {
        let (app, url) = (&app, format!("{base}/period"));
        let body = json!({"scope": scope, "key": key, "value": value});
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    let r = set("", "change", "2026-03-10").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let company = &r.body["company"];
    assert_eq!(company["settings"]["from"], "2026-02-10");
    assert_eq!(company["settings"]["after"], "2026-03-11");
    assert_eq!(company["timing"]["before"]["end"], "2026-03-09");
    assert_eq!(company["timing"]["planned"], true);
    assert_eq!(company["shifted"], false);
    let r = set("", "after", "2026-03-15").await;
    assert_eq!(r.body["company"]["shifted"], true);
    let r = set("", "auto", "").await;
    assert_eq!(r.body["company"]["settings"]["after"], "2026-03-11");
    let r = set("", "duration", "custom").await;
    assert_eq!(r.body["company"]["settings"]["from"], "2026-01-27");
    let r = set("", "custom", "600").await;
    assert_eq!(r.body["company"]["timing"]["why"], "days");
    assert_eq!(r.body["company"]["settings"]["from"], "");

    // Scopes are separate; unknown scopes and values are refused.
    let r = set(&first, "duration", "7").await;
    assert_eq!(r.body["scopes"][1]["settings"]["duration"], "7");
    assert_eq!(r.body["company"]["settings"]["duration"], "custom");
    assert_eq!(
        set(&format!("category:{first}"), "change", "").await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        set("", "duration", "30").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        set("", "change", "10.03.2026").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn implementation_company_message(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/implementation/message");

    // Nothing saved: three empty stages, «Черновик», «Выбрано 0 из 3», no current offer.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(r.body["label"], "draft");
    assert_eq!(r.body["chosen"], 0);
    assert_eq!(r.body["offer_ready"], false);
    let stages: Vec<&str> = r.body["stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["stage"].as_str().unwrap())
        .collect();
    assert_eq!(stages, ["discover", "consider", "return"]);
    assert_eq!(
        r.body["stages"][0]["variants"][1],
        json!({"text": "", "excerpt": ""})
    );
    assert_eq!(r.body["stages"][0]["selected"], Value::Null);

    let variant = |stage: &str, variant: u8, text: &str| {
        let (app, url) = (&app, format!("{base}/variant"));
        let body = json!({"stage": stage, "variant": variant, "text": text});
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    let choice = |stage: &str, variant: Value| {
        let (app, url) = (&app, format!("{base}/choice"));
        let body = json!({"stage": stage, "variant": variant});
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };

    // A written variant is saved trimmed; the card shows a cut text.
    let long = format!("{} {}", "Горячая пицца".repeat(8), "к двери ".repeat(10));
    let r = variant("discover", 1, &format!("  {long} ")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["stages"][0]["variants"][1]["text"], long.trim());
    let excerpt = r.body["stages"][0]["variants"][1]["excerpt"]
        .as_str()
        .unwrap();
    assert!(excerpt.ends_with('…'));
    assert_eq!(r.body["label"], "draft");

    // An empty slot cannot be chosen; a written one can; the edit keeps the choice.
    assert_eq!(
        choice("discover", json!(0)).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let r = choice("discover", json!(1)).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["stages"][0]["selected"], 1);
    assert_eq!(r.body["status"], "in_progress");
    assert_eq!(r.body["label"], "chosen");
    assert_eq!(r.body["chosen"], 1);
    let r = variant("discover", 1, "Пицца за 30 минут").await;
    assert_eq!(r.body["stages"][0]["selected"], 1);

    // All three old stage choices remain variants until a full creative is explicitly approved.
    variant("consider", 0, "Сравните состав").await;
    variant("return", 2, "Закажите снова").await;
    choice("consider", json!(0)).await;
    let r = choice("return", json!(2)).await;
    assert_eq!(r.body["status"], "in_progress");
    assert_eq!(r.body["chosen"], 3);

    // «Снять выбор».
    let r = choice("return", Value::Null).await;
    assert_eq!(r.body["stages"][2]["selected"], Value::Null);
    assert_eq!(r.body["stages"][2]["variants"][2]["text"], "Закажите снова");
    assert_eq!(r.body["chosen"], 2);

    // Invalid input.
    assert_eq!(
        variant("discover", 0, "   ").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        variant("discover", 0, &"я".repeat(241)).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        variant("discover", 3, "x").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        variant("later", 0, "x").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // A company offer with text makes the offer current; one tied to an undescribed segment does not.
    let seg = call(
        &app,
        "POST",
        &format!("{p}/segments"),
        c,
        Some(json!({})),
        None,
    )
    .await;
    let seg_id = seg.body["id"].as_str().unwrap().to_owned();
    let offer = call(&app, "POST", &format!("{p}/offers"), c, None, None).await;
    let offer_id = offer.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("{p}/offers/{offer_id}"),
        c,
        Some(json!({"segment_id": seg_id, "unified": "Пицца за 30 минут"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["offer_ready"], false);
    let r = call(
        &app,
        "PATCH",
        &format!("{p}/offers/{offer_id}"),
        c,
        Some(json!({"segment_id": null, "unified": "Пицца за 30 минут"})),
        Some("2"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["offer_ready"], true);

    // Other organizations see nothing.
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/variant"),
        Some(other.as_str()),
        Some(json!({"stage": "discover", "variant": 0, "text": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/02-gates-3-5.md «Что мы доносим до клиента · Продукт/Услуга».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn implementation_product_message(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let product = |name: &'static str| {
        let (app, url) = (&app, format!("{p}/products"));
        async move {
            let r = call(app, "POST", &url, c, Some(json!({"name": name})), None).await;
            assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
            r.body["id"].as_str().unwrap().to_owned()
        }
    };
    let pizza = product("Маргарита").await;
    let pasta = product("Карбонара").await;
    let base = format!("{p}/products/{pizza}/implementation/message");

    // Nothing saved: three empty stages, «Черновик», «Выбрано 0 из 3», no product offer.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(r.body["label"], "draft");
    assert_eq!(r.body["chosen"], 0);
    assert_eq!(r.body["offer_ready"], false);
    assert_eq!(r.body["stages"].as_array().unwrap().len(), 3);

    // Writing and choosing work as for the company, but only for this product.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/variant"),
        c,
        Some(json!({"stage": "consider", "variant": 2, "text": " Тонкое тесто "})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["stages"][1]["variants"][2]["text"], "Тонкое тесто");
    let r = call(
        &app,
        "PUT",
        &format!("{base}/choice"),
        c,
        Some(json!({"stage": "consider", "variant": 2})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["stages"][1]["selected"], 2);
    assert_eq!(r.body["status"], "in_progress");
    assert_eq!(r.body["chosen"], 1);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/choice"),
        c,
        Some(json!({"stage": "discover", "variant": 0})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    let other_product = format!("{p}/products/{pasta}/implementation/message");
    let r = call(&app, "GET", &other_product, c, None, None).await;
    assert_eq!(r.body["chosen"], 0);
    assert_eq!(r.body["stages"][1]["variants"][2]["text"], "");
    let company = call(
        &app,
        "GET",
        &format!("{p}/implementation/message"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(company.body["chosen"], 0);
    assert_eq!(company.body["stages"][1]["variants"][2]["text"], "");

    // A product offer with its unified wording makes the offer current — for that product only.
    let offer = call(
        &app,
        "POST",
        &format!("{p}/products/{pizza}/offers"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(offer.status, StatusCode::CREATED, "{:?}", offer.body);
    let offer_id = offer.body["id"].as_str().unwrap().to_owned();
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["offer_ready"], false);
    let r = call(
        &app,
        "PATCH",
        &format!("{p}/product-offers/{offer_id}"),
        c,
        Some(json!({"unified": "Пицца за 30 минут"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        call(&app, "GET", &base, c, None, None).await.body["offer_ready"],
        true
    );
    assert_eq!(
        call(&app, "GET", &other_product, c, None, None).await.body["offer_ready"],
        false
    );

    // An unknown product and other organizations see nothing.
    let unknown =
        format!("{p}/products/00000000-0000-0000-0000-000000000000/implementation/message");
    let r = call(&app, "GET", &unknown, c, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &format!("{unknown}/variant"),
        c,
        Some(json!({"stage": "discover", "variant": 0, "text": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/choice"),
        Some(other.as_str()),
        Some(json!({"stage": "consider", "variant": null})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Яндекс Вебмастер · Компания».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_webmaster(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");
    let mark = |s: &str, result: Value| {
        let (app, url) = (&app, format!("{base}/webmaster/steps/{s}"));
        async move { call(app, "PUT", &url, c, Some(json!({ "result": result })), None).await }
    };
    let state = |body: &Value, s: usize, i: usize| {
        body["webmaster"]["sections"][s]["steps"][i]["state"].clone()
    };

    // Five steps in three sections; without a site nothing can be confirmed.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let w = &r.body["webmaster"];
    assert_eq!(w["status"], "not_started");
    assert_eq!(
        (w["done"].as_u64(), w["total"].as_u64()),
        (Some(0), Some(5))
    );
    assert_eq!(w["site_target"], false);
    let numbers: Vec<&str> = w["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["steps"].as_array().unwrap().iter())
        .map(|s| s["number"].as_str().unwrap())
        .collect();
    assert_eq!(numbers, ["1.1", "1.2", "2.1", "2.2", "3.4"]);
    let unpublished: Vec<&str> = w["unpublished"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        unpublished,
        [
            "Главная страница",
            "Каталог (Хаб)",
            "Контакты",
            "Доставка и оплата",
            "О нас / история бренда",
            "СТРАНИЦА БЛОГА"
        ]
    );
    let r = mark("s11", json!("done")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    // Automatic checks are not ported; unknown steps do not exist.
    let r = mark("s21", json!("failed")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = mark("s31", json!("failed")).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND, "{:?}", r.body);
    // «Данных пока нет» works without a site: «Требует проверки», the block «В работе».
    let r = mark("s12", json!("review")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(state(&r.body, 0, 1), "needs_check");
    assert_eq!(r.body["webmaster"]["status"], "in_progress");
    assert_eq!(r.body["webmaster"]["sections"][0]["status"], "in_progress");
    // Only a confirmed step can be cleared.
    let r = mark("s12", Value::Null).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);

    // With the site both steps can be confirmed; the mark keeps the address it was made for.
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        c,
        Some(json!({"website": "a.ru"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    // The «Данных пока нет» mark was made for no address: it needs a recheck.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(state(&r.body, 0, 1), "recheck");
    assert_eq!(r.body["webmaster"]["address"], "https://a.ru");
    assert_eq!(r.body["webmaster"]["site_target"], true);
    assert_eq!(
        r.body["webmaster"]["unpublished"].as_array().unwrap().len(),
        5
    );
    mark("s11", json!("done")).await;
    let r = mark("s12", json!("done")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let w = &r.body["webmaster"];
    assert_eq!(state(&r.body, 0, 0), "ready");
    assert_eq!(
        w["sections"][0]["steps"][0]["made_for"],
        r#"["https://a.ru",""]"#
    );
    assert_eq!(w["sections"][0]["status"], "ready");
    assert_eq!(
        (w["done"].as_u64(), w["status"].as_str()),
        (Some(2), Some("in_progress"))
    );
    // «В сервисе обнаружена ошибка» wins; «Снять подтверждение» clears a confirmation.
    let r = mark("s12", json!("failed")).await;
    assert_eq!(r.body["webmaster"]["status"], "problem");
    let r = mark("s11", Value::Null).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(state(&r.body, 0, 0), "not_started");

    // The sidebar counts the block among the Gate 2 company units.
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/sidebar"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body[2]["blocks"], 14);
    assert_eq!(r.body[2]["steps"][3]["key"], "company-webmaster");
    assert_eq!(r.body[2]["steps"][3]["status"], "problem");

    // Gate 0: the «Яндекс Вебмастер» infrastructure row «Не требуется» turns the block off.
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/marketing-system"),
        c,
        Some(
            json!({"platform": {}, "infra": [{"key": "yandex-webmaster", "status": "not_needed"}], "channels": []}),
        ),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["webmaster"]["status"], "not_needed");
    assert_eq!(state(&r.body, 1, 0), "not_needed");
    let r = mark("s12", json!("review")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);

    // Other organizations see nothing.
    let other = register(&app, "other@example.com").await;
    let r = call(
        &app,
        "PUT",
        &format!("{base}/webmaster/steps/s11"),
        Some(other.as_str()),
        Some(json!({"result": "failed"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn implementation_company_tools(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/implementation/tools");

    // Nothing in Gate 0: every group and tool, «Нет реализации» except «Статьи / кейсы» («Не начато»).
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let groups: Vec<&str> = r.body["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["group"].as_str().unwrap())
        .collect();
    assert_eq!(
        groups,
        [
            "pr", "article", "cards", "site", "cart", "email", "reviews", "loyalty"
        ]
    );
    let pr = &r.body["groups"][0]["tools"][0];
    assert_eq!(pr["tool"], "pr_publications");
    assert_eq!(pr["stage"], "aware");
    assert_eq!(pr["status"], "no_implementation");
    assert_eq!(pr["choose_service"], true);
    assert_eq!(pr["service"], Value::Null);
    assert_eq!(r.body["groups"][1]["tools"][0]["status"], "not_started");
    assert_eq!(
        r.body["groups"][7]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["tool"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["referral", "loyalty"]
    );

    // «Сервис»: trimmed and saved; empty clears it; fixed services, unknown tools and long names are refused.
    let uri = format!("{base}/service");
    let set = |tool: &str, service: Value| {
        call(
            &app,
            "PUT",
            &uri,
            c,
            Some(json!({"tool": tool, "service": service})),
            None,
        )
    };
    let r = set("pr_publications", json!("  Pressfeed ")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["groups"][0]["tools"][0]["service"], "Pressfeed");
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["groups"][0]["tools"][0]["service"], "Pressfeed");
    let r = set("pr_publications", json!("  ")).await;
    assert_eq!(r.body["groups"][0]["tools"][0]["service"], Value::Null);
    assert_eq!(
        set("email_crm", json!("Mailchimp")).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        set("loyalty", json!("я".repeat(201))).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        set("blog", json!("x")).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Gate 0: «Яндекс Карты» «Не требуется» hides the Yandex card and makes «Сбор отзывов» «Не требуется».
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": {}, "infra": [],
            "channels": [{"key": "yandex-maps", "status": "not_needed"}]})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let cards = &r.body["groups"][2]["tools"];
    assert_eq!(cards.as_array().unwrap().len(), 1);
    assert_eq!(cards[0]["tool"], "google_organization");
    let reviews = r.body["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["group"] == "reviews")
        .unwrap();
    assert_eq!(reviews["tools"][0]["status"], "not_needed");

    // «Статьи / кейсы» follows the Gate 0 «Портфолио / кейсы» page: named but without a URL → «Не начато»,
    // with a URL → «Готово».
    let articles = |body: &Value| body["groups"][1]["tools"][0]["status"].clone();
    let page = |url: &str| {
        json!({"platform": {"pages": [{"id": "6b3f1d2e-0000-4000-8000-000000000001",
            "name": " Портфолио / кейсы ", "group": "conversion", "url": url}]},
            "infra": [], "channels": [{"key": "yandex-maps", "status": "not_needed"}]})
    };
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(page("")),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(articles(&r.body), "not_started");
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(page("https://a.ru/cases")),
        Some("2"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["groups"][1]["tools"][0]["tool"], "articles_cases");
    assert_eq!(articles(&r.body), "ready");

    // Other organizations see nothing.
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &uri,
        Some(other.as_str()),
        Some(json!({"tool": "loyalty", "service": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn implementation_company_blog(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/implementation/blog");
    let nil = "00000000-0000-0000-0000-000000000000";

    // No articles: «Не начато», «0 статей».
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "not_started");
    assert_eq!(r.body["count"], 0);
    assert_eq!(r.body["articles"], json!([]));

    // «+ Добавить статью»: one empty TOC and FAQ entry; the block is in progress.
    let r = call(&app, "POST", &format!("{base}/articles"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "in_progress");
    assert_eq!(r.body["count"], 1);
    let a = &r.body["articles"][0];
    assert_eq!(a["toc"], json!([""]));
    assert_eq!(a["faq"], json!([{"question": "", "answer": ""}]));
    assert_eq!(a["ready"], false);
    let article = a["id"].as_str().unwrap().to_owned();
    let uri = format!("{base}/articles/{article}");
    let edit = async |body: Value| call(&app, "PATCH", &uri, c, Some(body), None).await;

    for (field, value) in [
        ("title", "Как выбрать кофе"),
        ("summary", "Коротко о выборе"),
        ("publication_date", "2026-12-06"),
        ("reading_minutes", "5"),
        ("author_name", "Анна"),
        ("author_role", "Редактор"),
        ("cta_url", "https://example.com/shop"),
        ("author_social_url", "javascript:alert(1)"),
        ("body", "## Раздел\nТекст"),
    ] {
        let r = edit(json!({"op": "field", "field": field, "value": value})).await;
        assert_eq!(r.status, StatusCode::OK, "{field}: {:?}", r.body);
    }
    let r = edit(json!({"op": "toc", "index": 0, "value": "Введение"})).await;
    assert_eq!(r.body["articles"][0]["ready"], false);
    let r = edit(json!({"op": "faq", "index": 0, "part": "question", "value": "Почему?"})).await;
    assert_eq!(r.body["status"], "in_progress");
    let r = edit(json!({"op": "faq", "index": 0, "part": "answer", "value": "Потому что"})).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "ready");
    let a = &r.body["articles"][0];
    assert_eq!(a["ready"], true);
    assert_eq!(a["fields"]["title"], "Как выбрать кофе");
    assert_eq!(a["publication_day"], "2026-12-06");
    assert_eq!(a["cta_href"], "https://example.com/shop");
    assert_eq!(a["social_href"], Value::Null);
    assert_eq!(a["ratio"], "16/9");
    assert_eq!(a["body"][0]["kind"], "h2");
    assert_eq!(a["body"][1]["spans"][0]["text"], "Текст");

    // Lists: the last entry cannot go; a cleared field disappears.
    let r = edit(json!({"op": "remove_toc", "index": 0})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = edit(json!({"op": "add_faq"})).await;
    assert_eq!(r.body["articles"][0]["faq"].as_array().unwrap().len(), 2);
    let r = edit(json!({"op": "remove_faq", "index": 1})).await;
    assert_eq!(r.body["articles"][0]["faq"].as_array().unwrap().len(), 1);
    let r = edit(json!({"op": "field", "field": "title", "value": ""})).await;
    assert_eq!(r.body["articles"][0]["fields"]["title"], Value::Null);
    assert_eq!(r.body["status"], "in_progress");
    let r = edit(json!({"op": "field", "field": "nope", "value": "x"})).await;
    assert!(r.status.is_client_error());

    // Visual blocks: add, edit, move, remove.
    edit(json!({"op": "add_block", "kind": "paragraph"})).await;
    let r = edit(json!({"op": "add_block", "kind": "image"})).await;
    let blocks = r.body["articles"][0]["blocks"].as_array().unwrap().clone();
    let para = blocks[0]["id"].as_str().unwrap().to_owned();
    let image = blocks[1]["id"].as_str().unwrap().to_owned();
    let r = edit(json!({"op": "block", "block": image, "field": "src", "value": "https://img.example/a.png"})).await;
    assert_eq!(
        r.body["articles"][0]["blocks"][1]["src"],
        "https://img.example/a.png"
    );
    let r = edit(json!({"op": "block", "block": image, "field": "text", "value": "x"})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = edit(json!({"op": "move_block", "block": para, "direction": "down"})).await;
    assert_eq!(r.body["articles"][0]["blocks"][0]["id"], image.as_str());
    let r = edit(json!({"op": "move_block", "block": para, "direction": "down"})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = edit(json!({"op": "remove_block", "block": image})).await;
    assert_eq!(r.body["articles"][0]["blocks"].as_array().unwrap().len(), 1);

    // Product links: only catalog products; deleting the product drops the link.
    let product = call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(json!({"name": "Эфиопия"})),
        None,
    )
    .await;
    let product_id = product.body["id"].as_str().unwrap().to_owned();
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["products"][0]["name"], "Эфиопия");
    let r = edit(json!({"op": "product", "product": nil, "linked": true})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = edit(json!({"op": "product", "product": product_id, "linked": true})).await;
    assert_eq!(r.body["articles"][0]["products"], json!([product_id]));
    let r = edit(json!({"op": "product", "product": product_id, "linked": false})).await;
    assert_eq!(r.body["articles"][0]["products"], json!([]));
    edit(json!({"op": "product", "product": product_id, "linked": true})).await;
    let r = call(
        &app,
        "DELETE",
        &format!("{p}/products/{product_id}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["articles"][0]["products"], json!([]));

    // Unknown article → 404; other organizations see nothing.
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/articles/{nil}"),
        c,
        Some(json!({"op": "add_toc"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let other = register(&app, "other@example.com").await;
    let o = Some(other.as_str());
    let r = call(&app, "GET", &base, o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "PATCH", &uri, o, Some(json!({"op": "add_toc"})), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "POST", &format!("{base}/articles"), o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/03-calendar-reports-tools.md «Task journal»: add, edit, statuses, recurring, order, delete, CSV,
/// the sidebar units and tenancy.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn project_task_journal(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "journal@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}/journal");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["stats"],
        json!({"total": 0, "ready": 0, "percent": 0})
    );
    let sections: Vec<&str> = r.body["sections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["section"].as_str().unwrap())
        .collect();
    assert_eq!(sections, ["new", "regular", "work", "done"]);
    let today = r.body["today"].as_str().unwrap().to_owned();

    let add = async |section: &str, task: &str| {
        let r = call(
            &app,
            "POST",
            &format!("{base}/tasks"),
            c,
            Some(json!({"section": section, "task": task})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
        (
            r.body["id"].as_str().unwrap().to_owned(),
            r.body["journal"].clone(),
        )
    };
    // «+ Добавить задачу» (empty) and «+ Новая задача» (typed): the newest is on top, due today.
    let (a, _) = add("new", "").await;
    let (b, j) = add("new", "  Позвонить поставщику  ").await;
    let new = &j["sections"][0]["tasks"];
    assert_eq!(new[0]["id"], b);
    assert_eq!(new[0]["task"], "Позвонить поставщику");
    assert_eq!(new[0]["date"], today);
    assert_eq!(
        new[0]["options"],
        json!(["not_started", "in_progress", "ready"])
    );
    assert_eq!(new[1]["id"], a);
    assert_eq!(j["stats"]["total"], 2);
    let r = call(
        &app,
        "POST",
        &format!("{base}/tasks"),
        c,
        Some(json!({"section": "done"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Row fields.
    let field = async |id: &str, field: &str, value: &str| {
        call(
            &app,
            "PUT",
            &format!("{base}/tasks/{id}/field"),
            c,
            Some(json!({"field": field, "value": value})),
            None,
        )
        .await
    };
    let r = field(&a, "task", "=Обновить прайс").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        field(&a, "date", "2026-13-01").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        field(&a, "result", "Готово, отправлено").await.status,
        StatusCode::OK
    );

    // Statuses: «Готово» moves the task and counts.
    let status = async |id: &str, status: &str| {
        let r = call(
            &app,
            "PUT",
            &format!("{base}/tasks/{id}/status"),
            c,
            Some(json!({"status": status})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        r.body
    };
    let j = status(&a, "ready").await;
    assert_eq!(j["sections"][3]["tasks"][0]["id"], a);
    assert_eq!(j["stats"], json!({"total": 2, "ready": 1, "percent": 50}));
    let j = status(&b, "in_progress").await;
    assert_eq!(j["sections"][2]["tasks"][0]["id"], b);

    // A recurring task: «Готово» writes a record and the task waits for tomorrow.
    let (reg, j) = add("regular", "").await;
    assert_eq!(
        j["sections"][1]["tasks"][0]["options"],
        json!(["regular", "ready"])
    );
    assert_eq!(j["stats"]["total"], 2);
    let j = status(&reg, "in_progress").await;
    assert_eq!(j["sections"][1]["tasks"].as_array().unwrap().len(), 1);
    let j = status(&reg, "ready").await;
    assert!(j["sections"][1]["tasks"].as_array().unwrap().is_empty());
    assert_eq!(j["sections"][3]["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(j["stats"], json!({"total": 3, "ready": 2, "percent": 67}));

    // Drag order within «Новые».
    let (x, _) = add("new", "X").await;
    let (y, _) = add("new", "Y").await;
    let r = call(
        &app,
        "PUT",
        &format!("{base}/tasks/{y}/position"),
        c,
        Some(json!({"target": x, "after": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["sections"][0]["tasks"][0]["id"], x);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/tasks/{y}/position"),
        c,
        Some(json!({"target": b, "after": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // The sidebar: one unit per task (recurring included), titles from the tasks.
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/sidebar"),
        c,
        None,
        None,
    )
    .await;
    let reports = &r.body[6];
    assert_eq!(reports["slug"], "reports");
    assert_eq!(reports["blocks"], 6);
    assert_eq!(reports["steps"][0]["key"], format!("new:{x}"));
    assert_eq!(reports["steps"][0]["title"], "X");
    assert_eq!(reports["steps"][2]["key"], format!("regular:{reg}"));

    // CSV.
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("{base}/export.csv"))
                .header(header::COOKIE, cookie.as_str())
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(
        res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/csv")
    );
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(text.starts_with("\u{feff}Название,Срок,Статус,Результат\n"));
    assert!(text.contains("'=Обновить прайс,"));
    assert!(text.contains(",Готово,\"Готово, отправлено\""));

    // Delete.
    let r = call(&app, "DELETE", &format!("{base}/tasks/{x}"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["sections"][0]["tasks"].as_array().unwrap().len(), 1);
    let r = call(&app, "DELETE", &format!("{base}/tasks/{x}"), c, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    // Deleting the recurring task keeps its «Готово» record.
    let r = call(
        &app,
        "DELETE",
        &format!("{base}/tasks/{reg}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["sections"][3]["tasks"].as_array().unwrap().len(), 2);

    // Other organizations see nothing.
    let other = register(&app, "journal-other@example.com").await;
    let o = Some(other.as_str());
    assert_eq!(
        call(&app, "GET", &base, o, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    let r = call(
        &app,
        "POST",
        &format!("{base}/tasks"),
        o,
        Some(json!({"section": "new"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "DELETE", &format!("{base}/tasks/{b}"), o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

async fn approve_plan_creative(app: &Router, cookie: Option<&str>, message: &str, headline: &str) {
    let path = format!("{message}/creative");
    let draft = call(app, "GET", &path, cookie, None, None).await;
    assert_eq!(draft.status, StatusCode::OK, "{:?}", draft.body);
    let response = call(
        app,
        "PUT",
        &path,
        cookie,
        Some(json!({
            "source_revision": draft.body["source_revision"],
            "content": {
                "headline": headline, "description": "Сохранённое сообщение",
                "call_to_action": "Выбрать", "media_kind": "photo",
                "media_url": "https://shop.example/photo.jpg",
                "landing_url": "https://shop.example/product"
            }
        })),
        None,
    )
    .await;
    assert_eq!(response.status, StatusCode::OK, "{:?}", response.body);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn implementation_content_plan(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/implementation/plan");

    // A fresh plan: one week, «Обязательный минимум», base norm 6 (company 2, products 4), no message chosen.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["period"]["count"], 1);
    assert_eq!(r.body["period"]["unit"], "week");
    assert_eq!(r.body["priority"], "base");
    assert_eq!(r.body["base_format"], "case");
    assert_eq!(r.body["base_ad"], "paid_search");
    assert_eq!(r.body["progress"]["total"], 6);
    assert_eq!(r.body["progress"]["company"]["plan"], 2);
    assert_eq!(r.body["progress"]["product"]["plan"], 4);
    let directions = r.body["directions"].as_array().unwrap();
    assert_eq!(directions.len(), 3);
    assert_eq!(directions[0]["direction"], "discover");
    assert_eq!(directions[0]["message"], Value::Null);
    assert_eq!(directions[2]["visible"], false);
    let rows: Vec<&str> = directions[1]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["row"].as_str().unwrap())
        .collect();
    assert_eq!(
        rows,
        [
            "carousel",
            "case",
            "article",
            "long_video",
            "paid_search",
            "retarget",
            "cart"
        ]
    );
    let article = &directions[1]["rows"][2];
    assert_eq!(article["base"], true);
    assert_eq!(article["volume"]["text"], "articles_per_week");
    assert_eq!(
        article["platforms"].as_array().unwrap().last().unwrap(),
        "tilda_blog"
    );
    assert_eq!(r.body["docks"], json!([]));

    // «Все форматы» shows every row; the priority is only a view setting.
    let r = call(&app, "GET", &format!("{base}?priority=all"), c, None, None).await;
    assert_eq!(r.body["priority"], "all");
    assert_eq!(r.body["directions"][2]["visible"], true);

    // Period and base composition.
    let period = format!("{base}/period");
    let set_period = |body: Value| call(&app, "PUT", &period, c, Some(body), None);
    let r = set_period(json!({"count": 2, "unit": "quarter"})).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let r = set_period(json!({"count": 0, "unit": "week"})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/base"),
        c,
        Some(json!({"format": "carousel", "ad": "none"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["period"]["count"], 2);
    assert_eq!(r.body["period"]["weeks"], 26.0);
    assert_eq!(r.body["progress"]["total"], 52 + 26 + 78);
    assert_eq!(r.body["base_format"], "carousel");
    assert_eq!(r.body["base_ad"], "none");

    // «Запланировать» needs the chosen final message of the stage.
    let activities = format!("{base}/activities");
    let plan = |row: &str, topic: &str| {
        call(
            &app,
            "POST",
            &activities,
            c,
            Some(json!({"row": row, "topic": topic})),
            None,
        )
    };
    assert_eq!(
        plan("pr", "newsbreak").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let message = format!("{p}/implementation/message");
    call(
        &app,
        "PUT",
        &format!("{message}/variant"),
        c,
        Some(json!({"stage": "discover", "variant": 0, "text": "Кофе свежей обжарки"})),
        None,
    )
    .await;
    let r = call(
        &app,
        "PUT",
        &format!("{message}/choice"),
        c,
        Some(json!({"stage": "discover", "variant": 0})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        plan("pr", "newsbreak").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    approve_plan_creative(&app, c, &message, "Кофе свежей обжарки").await;
    let r = plan("pr", "newsbreak").await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let pr = r.body["id"].as_str().unwrap().to_owned();
    // The same row, topic and message twice; a wrong topic; a format row.
    for (row, topic) in [
        ("pr", "newsbreak"),
        ("pr", "video_banner"),
        ("short_video", "trend"),
    ] {
        assert_eq!(
            plan(row, topic).await.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{row} {topic}"
        );
    }
    let r = plan("paid_reach", "video_banner").await;
    let reach = r.body["id"].as_str().unwrap().to_owned();

    let r = call(&app, "GET", &format!("{base}?priority=all"), c, None, None).await;
    let discover = &r.body["directions"][0];
    assert_eq!(discover["message"], "Кофе свежей обжарки");
    let pr_row = discover["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["row"] == "pr")
        .unwrap();
    assert_eq!(pr_row["count"], 1);
    assert_eq!(pr_row["kind"], "external");
    assert_eq!(pr_row["topics"][0]["activity"], pr.as_str());
    let listed = discover["activities"].as_array().unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0]["number"], 1);
    assert_eq!(listed[0]["planned"], false);
    assert_eq!(listed[0]["tool"], "pr");
    assert_eq!(listed[1]["tool"], Value::Null);

    // «Дата планирования».
    let one = format!("{activities}/{pr}");
    let r = call(
        &app,
        "PATCH",
        &one,
        c,
        Some(json!({"scheduled_date": "2026-12-10"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &base, c, None, None).await;
    let first = &r.body["directions"][0]["activities"][0];
    assert_eq!(first["scheduled_date"], "2026-12-10");
    assert_eq!(first["planned"], true);

    // «Открыть инструмент»: only the activity's own group; parking; deleting the activity parks the group.
    let tools = format!("{base}/tools");
    let dock = |group: &str, activity: Value| {
        call(
            &app,
            "PUT",
            &tools,
            c,
            Some(json!({"group": group, "activity": activity})),
            None,
        )
    };
    for (group, activity) in [
        ("email", json!(pr)),
        ("pr", json!(reach)),
        ("article", Value::Null),
    ] {
        assert_eq!(
            dock(group, activity).await.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{group}"
        );
    }
    assert_eq!(dock("pr", json!(pr)).await.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["docks"], json!([{"group": "pr", "activity": pr}]));
    assert_eq!(dock("pr", Value::Null).await.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["docks"], json!([]));
    dock("pr", json!(pr)).await;
    let r = call(&app, "DELETE", &one, c, None, None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["docks"], json!([]));
    assert_eq!(r.body["directions"][0]["activities"][0]["number"], 1);
    let r = call(&app, "DELETE", &one, c, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Other organizations see nothing.
    let other = register(&app, "other@example.com").await;
    let o = Some(other.as_str());
    let r = call(&app, "GET", &base, o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let body = json!({"row": "pr", "topic": "newsbreak"});
    let r = call(&app, "POST", &activities, o, Some(body), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let body = json!({"scheduled_date": null});
    let r = call(
        &app,
        "PATCH",
        &format!("{activities}/{reach}"),
        o,
        Some(body),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let body = json!({"group": "pr", "activity": null});
    let r = call(&app, "PUT", &tools, o, Some(body), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/02-gates-3-5.md «Цель и период · Исходные показатели»: the company forecast period and the goal it checks.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn forecasting_company_goal_and_period(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/forecast/company");
    let period = format!("{base}/period");
    let put = |key: &str, value: &str| {
        let (app, url, body) = (&app, period.clone(), json!({"key": key, "value": value}));
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };

    // Nothing chosen: no duration, no goal, an empty registry, no budget.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["settings"],
        json!({"change": "", "duration": null, "custom": ""})
    );
    assert_eq!(r.body["timing"]["why"], "days");
    assert_eq!(r.body["timing"]["status"], "not_configured");
    assert_eq!(r.body["goal"]["valid"], false);
    assert_eq!(r.body["goal"]["metric"], Value::Null);
    assert_eq!(r.body["goal"]["missing"], json!(["metric", "target"]));
    assert_eq!(
        r.body["inputs"],
        json!({"budget": null, "desired_cpl": null, "campaigns": 0, "calendar": null, "search_groups": null})
    );

    // A week from a change date ten days ahead.
    let today =
        chrono::NaiveDate::parse_from_str(r.body["today"].as_str().unwrap(), "%Y-%m-%d").unwrap();
    let day = |n: i64| {
        (today + chrono::Duration::days(n))
            .format("%Y-%m-%d")
            .to_string()
    };
    let r = put("duration", "7").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["timing"]["why"], "change");
    let r = put("change", &day(10)).await;
    assert_eq!(r.body["timing"]["planned"], true);
    assert_eq!(r.body["timing"]["status"], "awaiting_start");
    assert_eq!(r.body["timing"]["before"]["start"], day(3));
    assert_eq!(r.body["timing"]["after"]["end"], day(17));
    assert_eq!(
        r.body["inputs"]["calendar"],
        json!({"planned": 0, "done": 0})
    );

    // «Своя» keeps the typed days; switching back keeps them too.
    let r = put("duration", "custom").await;
    assert_eq!(r.body["timing"]["why"], "days");
    let r = put("custom", "14").await;
    assert_eq!(r.body["timing"]["after"]["end"], day(24));
    let r = put("duration", "7").await;
    assert_eq!(r.body["settings"]["custom"], "14");
    assert_eq!(r.body["timing"]["n"], 7);

    // The description cannot confirm the metric or enable CPL calculations.
    let description = "155 заявок, включая запросы на заказ";
    let goal = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/goals"),
        c,
        Some(
            json!({"description": description, "target_value": "155", "deadline": day(30),
            "allowed_cost": "900"}),
        ),
        None,
    )
    .await;
    assert_eq!(goal.status, StatusCode::CREATED, "{:?}", goal.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["goal"]["metric"], Value::Null);
    assert_eq!(r.body["goal"]["target"], "155");
    assert_eq!(r.body["goal"]["valid"], false);
    assert_eq!(r.body["goal"]["target_readout"], Value::Null);
    assert_eq!(r.body["inputs"]["desired_cpl"], Value::Null);
    let goal_id = goal.body["id"].as_str().unwrap();
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/goals/{goal_id}"),
        c,
        Some(
            json!({"description": description, "metric": "leads", "target_value": "155",
                    "deadline": day(30), "allowed_cost": "900"}),
        ),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["goal"]["metric"], "leads");
    assert_eq!(r.body["goal"]["valid"], true);
    assert_eq!(r.body["goal"]["current"], false);
    assert_eq!(r.body["goal"]["target_readout"], Value::Null);
    assert_eq!(r.body["goal"]["missing"], json!(["deadline"]));
    assert_eq!(r.body["inputs"]["desired_cpl"], "900");
    // The deadline is the last forecast day: the goal is current and its target shows.
    let r = put("change", &day(22)).await;
    assert_eq!(r.body["timing"]["after"]["end"], day(29));
    let r = put("change", &day(23)).await;
    assert_eq!(r.body["timing"]["after"]["end"], day(30));
    assert_eq!(r.body["goal"]["current"], true);
    assert_eq!(r.body["goal"]["target_readout"], "155");
    assert_eq!(r.body["goal"]["missing"], json!([]));

    // Invalid values are refused; other organizations see nothing.
    assert_eq!(
        put("duration", "9").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        put("change", "2026-02-30").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let other = register(&app, "forecast-other@example.com").await;
    let o = Some(other.as_str());
    assert_eq!(
        call(&app, "GET", &base, o, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    let r = call(
        &app,
        "PUT",
        &period,
        o,
        Some(json!({"key": "change", "value": ""})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    // The owner's period is unchanged.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["settings"]["change"], day(23));
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn implementation_content_plan_visualization(pool: PgPool) {
    use chrono::{Datelike, Duration};
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/implementation/plan");
    let viz = format!("{base}/visualization");
    let today = chrono::Utc::now().date_naive();
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let iso = |d: chrono::NaiveDate| d.format("%Y-%m-%d").to_string();

    // An empty plan: one week, «Обязательный минимум», nothing planned.
    let r = call(&app, "GET", &viz, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["ideas"], 0);
    assert_eq!(
        r.body["coverage"],
        json!({"covered": 0, "total": 6, "campaign": "not_confirmed"})
    );
    let rows: Vec<&str> = r.body["summary"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["row"].as_str().unwrap())
        .collect();
    assert_eq!(
        rows,
        [
            "short_video",
            "paid_reach",
            "case",
            "article",
            "paid_search"
        ]
    );
    assert_eq!(
        r.body["summary"][0]["plan"],
        json!({"text": "per_period", "n": 2})
    );
    assert_eq!(r.body["quarter"]["target"], 50);
    assert_eq!(r.body["unused_pairs"].as_array().unwrap().len(), 21);
    assert_eq!(r.body["stale_topics"].as_array().unwrap().len(), 6);
    assert_eq!(r.body["week"]["start"], iso(monday));
    assert_eq!(
        r.body["week"]["options"],
        json!([{"start": iso(monday), "end": iso(monday + Duration::days(6))}])
    );
    assert_eq!(r.body["days"].as_array().unwrap().len(), 7);
    assert_eq!(r.body["bank"], json!([]));
    let r = call(&app, "GET", &format!("{viz}?priority=scale"), c, None, None).await;
    assert_eq!(r.body["summary"], json!([]));

    // A planned activity without a day is in the bank; with a day of the week it is on that day.
    let message = format!("{p}/implementation/message");
    call(
        &app,
        "PUT",
        &format!("{message}/variant"),
        c,
        Some(json!({"stage": "discover", "variant": 0, "text": "Кофе"})),
        None,
    )
    .await;
    call(
        &app,
        "PUT",
        &format!("{message}/choice"),
        c,
        Some(json!({"stage": "discover", "variant": 0})),
        None,
    )
    .await;
    approve_plan_creative(&app, c, &message, "Кофе").await;
    let r = call(
        &app,
        "POST",
        &format!("{base}/activities"),
        c,
        Some(json!({"row": "pr", "topic": "newsbreak"})),
        None,
    )
    .await;
    let pr = r.body["id"].as_str().unwrap().to_owned();
    let r = call(&app, "GET", &format!("{viz}?priority=all"), c, None, None).await;
    assert_eq!(r.body["bank_total"], 1);
    assert_eq!(r.body["bank"][0]["source"], "activity");
    assert_eq!(r.body["bank"][0]["number"], 1);
    assert_eq!(r.body["bank"][0]["kind"], "external");
    assert_eq!(r.body["bank"][0]["options"].as_array().unwrap().len(), 7);
    let pr_row = r.body["summary"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["row"] == "pr")
        .unwrap()
        .clone();
    assert_eq!(
        (pr_row["bank"].clone(), pr_row["planned"].clone()),
        (json!(1), json!(0))
    );
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/activities/{pr}"),
        c,
        Some(json!({"scheduled_date": iso(monday)})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &viz, c, None, None).await;
    assert_eq!(r.body["bank"], json!([]));
    assert_eq!(r.body["days"][0]["items"][0]["id"], pr.as_str());

    // Blog articles: listed once they have a title (or a day); their day can be chosen here.
    let r = call(
        &app,
        "POST",
        &format!("{p}/implementation/blog/articles"),
        c,
        None,
        None,
    )
    .await;
    let article = r.body["articles"][0]["id"].as_str().unwrap().to_owned();
    let r = call(&app, "GET", &viz, c, None, None).await;
    assert_eq!(r.body["bank_total"], 0);
    let r = call(
        &app,
        "PATCH",
        &format!("{p}/implementation/blog/articles/{article}"),
        c,
        Some(json!({"op": "field", "field": "title", "value": "Как выбрать кофе"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &viz, c, None, None).await;
    assert_eq!(r.body["bank"][0]["source"], "article");
    assert_eq!(r.body["bank"][0]["title"], "Как выбрать кофе");
    assert_eq!(r.body["bank"][0]["row"], "article");
    let day = format!("{base}/articles/{article}");
    let r = call(
        &app,
        "PUT",
        &day,
        c,
        Some(json!({"scheduled_date": iso(monday + Duration::days(2))})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &viz, c, None, None).await;
    assert_eq!(r.body["days"][2]["items"][0]["id"], article.as_str());
    assert_eq!(r.body["coverage"]["covered"], 1);
    let article_row = &r.body["summary"][3];
    assert_eq!(article_row["row"], "article");
    assert_eq!(article_row["planned"], 1);
    // Back to the bank, then another week.
    let body = json!({"scheduled_date": null});
    let r = call(&app, "PUT", &day, c, Some(body), None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let next = iso(monday + Duration::days(8));
    let r = call(&app, "GET", &format!("{viz}?week={next}"), c, None, None).await;
    assert_eq!(r.body["week"]["start"], iso(monday + Duration::days(7)));
    assert_eq!(r.body["week"]["previous"], iso(monday));
    assert_eq!(r.body["bank"][0]["id"], article.as_str());
    assert_eq!(r.body["bank"][0]["options"].as_array().unwrap().len(), 14);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/articles/{}", uuid::Uuid::now_v7()),
        c,
        Some(json!({"scheduled_date": null})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Other organizations see nothing.
    let other = register(&app, "other@example.com").await;
    let o = Some(other.as_str());
    let r = call(&app, "GET", &viz, o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &day,
        o,
        Some(json!({"scheduled_date": null})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn content_plan_calendar_shared_publications(pool: PgPool) {
    use chrono::{Datelike, Duration};
    let app = app(pool, true);
    let cookie = register(&app, "publications@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let create_product = async |name: &str| {
        let r = call(
            &app,
            "POST",
            &format!("{p}/products"),
            c,
            Some(json!({"name": name})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::CREATED);
        r.body["id"].as_str().unwrap().to_owned()
    };
    let product = create_product("Коза").await;
    let other = create_product("Кошка").await;
    let calendar = format!("{p}/calendar");
    let events = format!("{calendar}/events");
    let plan = format!("{p}/products/{product}/implementation/plan");
    let viz = format!("{plan}/visualization");
    let today = chrono::Utc::now().date_naive();
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let date = |n: i64| (monday + Duration::days(n)).to_string();
    let formats = [
        "Короткое вертикальное видео · RUTUBE Shorts / TikTok",
        "Блог / SEO-статья · Tilda Потоки / Дзен / MAX",
        "Фото / кейс · MAX",
        "Короткое вертикальное видео · RUTUBE Shorts / TikTok",
        "Блог / SEO-статья · Tilda Потоки / Дзен / MAX",
        "Блог / SEO-статья · Tilda Потоки / Дзен / MAX",
    ];
    let add = async |body: Value| {
        let r = call(&app, "POST", &events, c, Some(body), None).await;
        assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
        r.body["id"].as_str().unwrap().to_owned()
    };
    let mut ids = Vec::new();
    for (index, format) in formats.iter().enumerate() {
        ids.push(
            add(
                json!({"title": format!("Публикация {index}"), "date": date(index as i64 + 1),
            "type": "content", "product_ids": [product], "format": format}),
            )
            .await,
        );
    }
    let other_id = add(
        json!({"title": "Другой продукт", "date": date(1), "type": "content",
        "product_ids": [other], "format": formats[0]}),
    )
    .await;
    let company_id = add(
        json!({"title": "Компания", "date": date(1), "type": "content",
        "format": formats[0]}),
    )
    .await;
    let read = async |url: &str| {
        let r = call(&app, "GET", url, c, None, None).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        r.body
    };
    let body = read(&viz).await;
    assert_eq!(body["coverage"]["covered"], 6);
    assert_eq!(body["coverage"]["total"], 6);
    assert_eq!(body["quarter"]["published"], 0);
    assert_eq!(body["bank_total"], 0);
    for (index, id) in ids.iter().enumerate() {
        let day = &body["days"][index + 1];
        assert_eq!(day["publications"].as_array().unwrap().len(), 1);
        assert_eq!(day["publications"][0]["id"], id.as_str());
        assert_eq!(day["publications"][0]["format"], formats[index]);
        assert_eq!(day["publications"][0]["status"], "planned");
        assert_eq!(day["publications"][0]["date"], day["date"]);
    }
    for (row, count) in [("short_video", 2), ("case", 1), ("article", 3)] {
        let summary = body["summary"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["row"] == row)
            .unwrap();
        assert_eq!(summary["planned"], count);
    }
    assert_eq!(read(&plan).await["progress"]["product"]["created"], 0);
    for (url, id) in [
        (
            format!("{p}/products/{other}/implementation/plan/visualization"),
            other_id,
        ),
        (format!("{p}/implementation/plan/visualization"), company_id),
    ] {
        let other_body = read(&url).await;
        assert_eq!(
            other_body["days"][1]["publications"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(other_body["days"][1]["publications"][0]["id"], id);
    }
    let card = read(&format!("{calendar}?range=day&date={}", date(1))).await;
    let event = card["view"]["day"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["event"]["id"] == ids[0])
        .unwrap();
    let uri = format!("{events}/{}", ids[0]);
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"title": "Перенос", "date": date(8),
        "revision": event["event"]["revision"], "type": "content", "format": formats[0],
        "product_ids": [product]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let body = read(&viz).await;
    assert_eq!(body["coverage"]["covered"], 5);
    assert!(body["days"][1]["publications"].is_null());
    let next = format!("{viz}?week={}", date(8));
    let body = read(&next).await;
    assert_eq!(body["days"][1]["publications"].as_array().unwrap().len(), 1);
    assert_eq!(body["days"][1]["publications"][0]["id"], ids[0]);
    assert_eq!(body["week"]["coverage"]["covered"], 1);
    assert_eq!(body["week"]["coverage"]["total"], 6);
    let card = read(&format!("{calendar}?range=day&date={}", date(2))).await;
    let event = card["view"]["day"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["event"]["id"] == ids[1])
        .unwrap();
    let r = call(
        &app,
        "POST",
        &format!("{events}/{}/actions", ids[1]),
        c,
        Some(
            json!({"action": "cancelled", "date": date(2), "revision": event["event"]["revision"]}),
        ),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let body = read(&viz).await;
    assert_eq!(body["coverage"]["covered"], 4);
    assert_eq!(body["days"][2]["publications"][0]["status"], "cancelled");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_tool_groups(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/evaluation/tools");
    let platforms = |scope: &Value| -> Vec<String> {
        scope["groups"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["platform"].as_str().unwrap().to_owned())
            .collect()
    };

    // Nothing in Gate 0: every group, «Не загружено» everywhere except «Поиск».
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        platforms(&r.body["company"]),
        [
            "google",
            "yandex",
            "meta",
            "vk",
            "telegram",
            "email",
            "site",
            "pr",
            "retention"
        ]
    );
    assert_eq!(
        platforms(&r.body["product"]),
        [
            "google", "yandex", "meta", "vk", "telegram", "email", "site", "pr"
        ]
    );
    let yandex = &r.body["company"]["groups"][1];
    assert_eq!(yandex["categories"][0]["category"], "ads");
    assert_eq!(
        yandex["categories"][0]["direct"],
        json!([{"tool": "yandex_search", "status": null},
            {"tool": "yandex_rsya", "status": "not_loaded"}])
    );
    assert_eq!(
        yandex["categories"][1]["tools"],
        json!([{"tool": "yandex_organic", "status": "not_loaded"}])
    );
    let separate: Vec<&str> = r.body["company"]["separate"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["tool"].as_str().unwrap())
        .collect();
    assert_eq!(
        separate,
        ["yandex_metrika", "yandex_business", "review_collection"]
    );
    assert_eq!(
        r.body["product"]["separate"],
        json!([{"tool": "yandex_metrika", "status": "not_loaded"}])
    );

    // Gate 0: Meta Ads and Яндекс Директ «Не требуется» → no Meta group, no «Яндекс Директ» placements.
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": {}, "channels": [],
            "infra": [{"key": "meta-ads", "status": "not_needed"},
                {"key": "yandex-direct", "status": "not_needed"}]})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    for scope in ["company", "product"] {
        assert!(!platforms(&r.body[scope]).contains(&"meta".to_owned()));
        let yandex = &r.body[scope]["groups"][1];
        assert_eq!(yandex["platform"], "yandex");
        assert_eq!(
            yandex["categories"],
            json!([{"category": "organic_search", "direct": [],
                "tools": [{"tool": "yandex_organic", "status": "not_loaded"}]}])
        );
    }

    // Other organizations see nothing.
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Яндекс Метрика · Компания» → «Sidebar units»: the block counts as the live units
/// «счётчик» and «конверсионная цель» in Gate 2, from the saved marks and values.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_metrika_sidebar_units(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");
    let sidebar = format!("/api/projects/{project}/sidebar");
    let mark = |s: &str, result: Value| {
        let (app, url) = (
            &app,
            format!("{base}/services/company-yandex-metrika/steps/{s}"),
        );
        async move { call(app, "PUT", &url, c, Some(json!({ "result": result })), None).await }
    };
    let units = || {
        let (app, uri) = (&app, &sidebar);
        async move {
            let r = call(app, "GET", uri, c, None, None).await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
            assert_eq!(r.body[2]["blocks"], 14);
            let steps = r.body[2]["steps"].as_array().unwrap().clone();
            let at = |i: usize| {
                (
                    steps[i]["key"].as_str().unwrap().to_owned(),
                    steps[i]["status"].as_str().unwrap().to_owned(),
                )
            };
            (at(1), at(2))
        }
    };
    let pair = |a: &str, b: &str| {
        (
            ("company-counter".to_owned(), a.to_owned()),
            ("company-goal".to_owned(), b.to_owned()),
        )
    };

    assert_eq!(units().await, pair("not_started", "not_started"));

    // A counter ID without a confirmation → 1.2 «Требует повторной проверки» → the counter unit «В работе».
    let r = call(
        &app,
        "PUT",
        &format!("{base}/metrika"),
        c,
        Some(json!({"counter_id": "12345"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(units().await, pair("in_progress", "not_started"));

    // 2.4 and 2.5 belong to neither unit.
    let r = mark("s25", json!("failed")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(units().await, pair("in_progress", "not_started"));

    // A goal step «Проблема» → the goal unit «Проблема»; «Требует проверки» → «В работе».
    let r = mark("s4tags", json!("failed")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(units().await, pair("in_progress", "problem"));
    let r = mark("s4tags", json!("review")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(units().await, pair("in_progress", "in_progress"));

    // Every goal step done while section 1 is not ready → the goal unit stays «В работе».
    for s in [
        "s311",
        "s312",
        "s313",
        "s314",
        "s315",
        "s316",
        "s317",
        "s321",
        "s322",
        "s331",
        "s332",
        "s333",
        "s334",
        "s335",
        "s4content",
        "s4tags",
    ] {
        let r = mark(s, json!("done")).await;
        assert_eq!(r.status, StatusCode::OK, "{s}: {:?}", r.body);
    }
    assert_eq!(units().await, pair("in_progress", "in_progress"));

    // Section 1 confirmed (1.4 «Подтвердить сверку» sets «Найден») → the goal unit is «Готово».
    for s in ["s11", "s12", "s13", "s14"] {
        let r = mark(s, json!("done")).await;
        assert_eq!(r.status, StatusCode::OK, "{s}: {:?}", r.body);
    }
    assert_eq!(units().await, pair("in_progress", "ready"));
}

/// docs/domain/02-gates-3-5.md «Маркетинговая воронка 5A · Компания»: the stage checklists read the real statuses of
/// their source blocks; the sidebar's Gate 5 company steps follow the stages.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn forecasting_company_marketing_funnel_5a(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/forecast/company/funnel");
    let sources = |stage: &Value| -> Vec<String> {
        stage["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["source"].as_str().unwrap().to_owned())
            .collect()
    };

    // A new project: every item needs checking, A5 has none.
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let stages = r.body["stages"].as_array().unwrap();
    let keys: Vec<&str> = stages
        .iter()
        .map(|s| s["stage"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["aware", "appeal", "ask", "act", "advocate"]);
    assert_eq!(
        sources(&stages[0]),
        ["brand_purpose", "segmentation", "smm_strategy", "channels"]
    );
    assert_eq!(sources(&stages[1]), ["positioning", "offer", "site_pages"]);
    assert_eq!(
        sources(&stages[2]),
        ["keyword_foundation", "project_comparison", "trust_block"]
    );
    assert_eq!(sources(&stages[3]), ["metrika", "legal_pages"]);
    assert_eq!(stages[4]["entries"], json!([]));
    assert!(stages.iter().all(|s| s["complete"] == false));
    assert_eq!(
        stages[0]["entries"][0],
        json!({"source": "brand_purpose", "ready": false, "fact": null})
    );
    assert_eq!(stages[1]["metrics"], json!(["clicks", "cpc", "ctr"]));
    assert_eq!(stages[4]["metrics"], json!(["referrals", "repeat_sales"]));

    // The brand text is a hypothesis; a confirmed company phrase makes «Фундамент ключевых слов» ready.
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/brand-purpose"),
        c,
        Some(json!({"unified": "Тёплый ужин без хлопот"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let keywords = format!("/api/projects/{project}/keywords");
    let row = call(&app, "POST", &keywords, c, None, None).await;
    assert_eq!(row.status, StatusCode::CREATED, "{:?}", row.body);
    let kw = row.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("{keywords}/{kw}"),
        c,
        Some(json!({"value": " доставка пиццы "})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "POST",
        &format!("{keywords}/{kw}/confirm"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let r = call(&app, "GET", &uri, c, None, None).await;
    let stages = r.body["stages"].as_array().unwrap();
    assert_eq!(
        stages[0]["entries"][0]["fact"],
        json!({"certainty": "hypothesis", "items": ["Тёплый ужин без хлопот"]})
    );
    // The ready item moves after the open ones.
    assert_eq!(
        sources(&stages[2]),
        ["project_comparison", "trust_block", "keyword_foundation"]
    );
    assert_eq!(
        stages[2]["entries"][2],
        json!({"source": "keyword_foundation", "ready": true,
            "fact": {"certainty": "confirmed", "items": ["доставка пиццы"]}})
    );
    assert_eq!(stages[2]["complete"], false);

    // The sidebar lists the five company stages «В работе» until complete, then «Прогноз».
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/sidebar"),
        c,
        None,
        None,
    )
    .await;
    let steps = r.body[5]["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 6);
    assert!(steps[..5].iter().all(|s| s["status"] == "in_progress"));

    // Other organizations see nothing.
    let other = register(&app, "funnel-other@example.com").await;
    assert_eq!(
        call(&app, "GET", &uri, Some(other.as_str()), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

/// docs/domain/03-calendar-reports-tools.md «Точка отсчёта (live 2.3.526)»: «Текущая цель», the first checkpoint,
/// the same data refused, a new version after a change, sources of an archived goal, members only.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn report_baseline_checkpoints(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "baseline@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/report/baseline");
    let capture = format!("{base}/checkpoints");

    // A new project: no checkpoint, no goal («Нет данных», «Источник не установлен»).
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["checkpoints"], json!([]));
    assert_eq!(r.body["goal"]["description"], Value::Null);
    assert_eq!(r.body["goal"]["metric"], Value::Null);
    assert_eq!(r.body["goal_period"], Value::Null);
    assert_eq!(
        r.body["goal"]["source"],
        json!({"state": "unset", "label": ""})
    );

    // The primary goal keeps its target while the metric is unselected.
    let goals = format!("/api/projects/{project}/goals");
    let g = call(
        &app,
        "POST",
        &goals,
        c,
        Some(json!({"description": "155 заявок", "target_value": "155", "budget": "300000"})),
        None,
    )
    .await;
    assert_eq!(g.status, StatusCode::CREATED, "{:?}", g.body);
    let goal_id = g.body["id"].as_str().unwrap().to_owned();
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["goal"]["description"], "155 заявок");
    assert_eq!(r.body["goal"]["metric"], Value::Null);
    assert_eq!(r.body["goal"]["target"], "155");
    assert_eq!(r.body["goal"]["budget"], "300000");
    assert_eq!(
        r.body["goal"]["source"],
        json!({"state": "goal", "label": "155 заявок"})
    );

    // «Зафиксировать точку отсчёта»: the project name, the goal and the 14 Gate 2 company blocks.
    let r = call(&app, "POST", &capture, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["outcome"], "recorded");
    let first = &r.body["baseline"]["checkpoints"][0];
    assert_eq!(first["name"], "Кофейня");
    assert_eq!(first["goal"]["description"], "155 заявок");
    assert_eq!(first["goal"]["target"], "155");
    let readiness = first["readiness"].as_array().unwrap();
    assert_eq!(readiness.len(), 14, "{readiness:?}");
    assert_eq!(
        readiness[0],
        json!({"key": "company-domain", "status": "not_started"})
    );

    // Same data again: nothing saved.
    let r = call(&app, "POST", &capture, c, None, None).await;
    assert_eq!(r.body["outcome"], "unchanged");
    assert_eq!(
        r.body["baseline"]["checkpoints"].as_array().unwrap().len(),
        1
    );

    // A goal change → a new version; the first keeps its values.
    let r = call(
        &app,
        "PATCH",
        &format!("{goals}/{goal_id}"),
        c,
        Some(json!({"description": "200 заявок", "metric": "leads", "target_value": "200", "budget": "300000", "deadline": "2027-03-31"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "POST", &capture, c, None, None).await;
    assert_eq!(r.body["outcome"], "recorded");
    let list = r.body["baseline"]["checkpoints"].as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["goal"]["description"], "155 заявок");
    assert_eq!(list[0]["goal"]["target"], "155");
    assert_eq!(list[0]["goal"]["metric"], Value::Null);
    assert_eq!(list[1]["goal"]["target"], "200");
    assert_eq!(list[1]["goal"]["metric"], "leads");
    assert_eq!(r.body["baseline"]["goal"]["metric"], "leads");
    // The source reads the goal as it is now.
    assert_eq!(list[0]["goal"]["source"]["label"], "200 заявок");

    assert_eq!(
        r.body["baseline"]["goal_period"],
        json!({"start": null, "end": "2027-03-31", "weekly_minimum": null})
    );
    assert!(list[0].get("goal_period").is_none());

    let create_product = |name| {
        let path = format!("/api/projects/{project}/products");
        let app = &app;
        async move {
            let r = call(app, "POST", &path, c, Some(json!({"name": name})), None).await;
            assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
            r.body["id"].as_str().unwrap().to_owned()
        }
    };
    let goat = create_product("Коза").await;
    let hat = create_product("Шапка Коза").await;
    for (product, plan, target, period) in [
        (
            &goat,
            json!({"metric": "leads", "mode": "weekly", "start": "2026-12-07", "weeks": "2", "target": "10"}),
            "20",
            json!({"start": "2026-12-07", "end": "2026-12-20", "weekly_minimum": "10"}),
        ),
        (
            &hat,
            json!({"metric": "leads", "mode": "range", "start": "2026-12-21", "end": "2026-12-31", "target": "7"}),
            "7",
            json!({"start": "2026-12-21", "end": "2026-12-31", "weekly_minimum": null}),
        ),
    ] {
        let r = call(
            &app,
            "PUT",
            &format!("/api/projects/{project}/products/{product}/goal"),
            c,
            Some(plan),
            Some("0"),
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        let r = call(
            &app,
            "GET",
            &format!("{base}?product={product}"),
            c,
            None,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        assert_eq!(r.body["goal"]["target"], target);
        assert_eq!(r.body["goal_period"], period);
    }
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["goal"]["target"], "200");
    assert_eq!(r.body["goal_period"]["end"], "2027-03-31");
    assert_eq!(r.body["goal_period"]["weekly_minimum"], Value::Null);

    // The goal archived: the checkpoints' source is unavailable, the current goal unset.
    let r = call(
        &app,
        "POST",
        &format!("{goals}/{goal_id}/archive"),
        c,
        None,
        None,
    )
    .await;
    assert!(r.status.is_success(), "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        r.body["checkpoints"][0]["goal"]["source"],
        json!({"state": "unavailable", "label": goal_id})
    );
    assert_eq!(r.body["goal"]["source"]["state"], "unset");

    // Other users see nothing.
    let other = register(&app, "baseline-other@example.com").await;
    let r = call(&app, "GET", &base, Some(&other), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "POST", &capture, Some(&other), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "GET", &base, None, None, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

/// docs/domain/02-gates-3-5.md «Контент-план · Продукт/Услуга» and «Визуализация идей контент-плана ·
/// Продукт/Услуга».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn implementation_product_content_plan(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let product = |name: &'static str| {
        let (app, url) = (&app, format!("{p}/products"));
        async move {
            let r = call(app, "POST", &url, c, Some(json!({"name": name})), None).await;
            assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
            r.body["id"].as_str().unwrap().to_owned()
        }
    };
    let pizza = product("Маргарита").await;
    let pasta = product("Карбонара").await;
    let base = format!("{p}/products/{pizza}/implementation/plan");
    let pasta_plan = format!("{p}/products/{pasta}/implementation/plan");
    let company = format!("{p}/implementation/plan");

    // A fresh product plan: one week, the whole base norm on «Продукт / Услуга · 100%», only the paid activities.
    let r = call(&app, "GET", &format!("{base}?priority=all"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["period"]["count"], 1);
    assert_eq!(r.body["progress"]["total"], 6);
    assert_eq!(r.body["progress"]["company"], Value::Null);
    assert_eq!(r.body["progress"]["product"]["plan"], 6);
    assert_eq!(r.body["progress"]["product"]["remaining"], 6);
    let rows = |body: &Value, d: usize| -> Vec<String> {
        body["directions"][d]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["row"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(rows(&r.body, 0), ["short_video", "paid_reach"]);
    assert_eq!(
        rows(&r.body, 1),
        [
            "carousel",
            "case",
            "article",
            "long_video",
            "paid_search",
            "retarget"
        ]
    );
    assert_eq!(rows(&r.body, 2), ["stories"]);
    assert_eq!(r.body["docks"], json!([]));

    // Its own period and base composition; the company plan and other products are unchanged.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/period"),
        c,
        Some(json!({"count": 2, "unit": "week"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let base_settings = format!("{base}/base");
    let (format, ad) = tokio::join!(
        call(
            &app,
            "PUT",
            &base_settings,
            c,
            Some(json!({"format": "carousel"})),
            None
        ),
        call(
            &app,
            "PUT",
            &base_settings,
            c,
            Some(json!({"ad": "paid_reach"})),
            None
        ),
    );
    assert_eq!(format.status, StatusCode::NO_CONTENT, "{:?}", format.body);
    assert_eq!(ad.status, StatusCode::NO_CONTENT, "{:?}", ad.body);
    let empty = call(&app, "PUT", &base_settings, c, Some(json!({})), None).await;
    assert_eq!(empty.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["period"]["count"], 2);
    assert_eq!(r.body["progress"]["product"]["plan"], 12);
    assert_eq!(r.body["base_format"], "carousel");
    assert_eq!(r.body["base_ad"], "paid_reach");
    let r = call(&app, "GET", &company, c, None, None).await;
    assert_eq!(r.body["period"]["count"], 1);
    assert_eq!(r.body["base_format"], "case");
    assert_eq!(r.body["progress"]["company"]["plan"], 2);
    assert_eq!(r.body["progress"]["product"]["plan"], 4);
    let r = call(&app, "GET", &pasta_plan, c, None, None).await;
    assert_eq!(r.body["period"]["count"], 1);

    // «Запланировать» uses the product's message, not the company's.
    let activities = format!("{base}/activities");
    let plan = |row: &'static str, topic: &'static str| {
        call(
            &app,
            "POST",
            &activities,
            c,
            Some(json!({"row": row, "topic": topic})),
            None,
        )
    };
    let choose = |url: String, text: &'static str| {
        let app = &app;
        async move {
            call(
                app,
                "PUT",
                &format!("{url}/variant"),
                c,
                Some(json!({"stage": "discover", "variant": 0, "text": text})),
                None,
            )
            .await;
            let r = call(
                app,
                "PUT",
                &format!("{url}/choice"),
                c,
                Some(json!({"stage": "discover", "variant": 0})),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        }
    };
    choose(format!("{p}/implementation/message"), "Кофейня у дома").await;
    assert_eq!(
        plan("paid_reach", "video_banner").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    choose(
        format!("{p}/products/{pizza}/implementation/message"),
        "Горячая пицца за 30 минут",
    )
    .await;
    assert_eq!(
        plan("paid_reach", "video_banner").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    approve_plan_creative(
        &app,
        c,
        &format!("{p}/implementation/message"),
        "Кофейня у дома",
    )
    .await;
    approve_plan_creative(
        &app,
        c,
        &format!("{p}/products/{pizza}/implementation/message"),
        "Горячая пицца за 30 минут",
    )
    .await;
    let r = plan("paid_reach", "video_banner").await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let reach = r.body["id"].as_str().unwrap().to_owned();
    // Company activities are not part of a product plan; the same activity is planned once.
    assert_eq!(
        plan("pr", "newsbreak").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        plan("paid_reach", "video_banner").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let r = call(&app, "GET", &format!("{base}?priority=all"), c, None, None).await;
    let discover = &r.body["directions"][0];
    assert_eq!(discover["message"], "Горячая пицца за 30 минут");
    assert_eq!(discover["activities"][0]["id"], reach.as_str());
    assert_eq!(discover["activities"][0]["number"], 1);
    assert_eq!(discover["activities"][0]["tool"], Value::Null);
    assert_eq!(discover["rows"][1]["topics"][0]["activity"], reach.as_str());
    // The company plan keeps its own message and activities.
    let r = call(
        &app,
        "POST",
        &format!("{company}/activities"),
        c,
        Some(json!({"row": "paid_reach", "topic": "video_banner"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let company_reach = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "GET",
        &format!("{company}?priority=all"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["directions"][0]["message"], "Кофейня у дома");
    let listed = r.body["directions"][0]["activities"].as_array().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["id"], company_reach.as_str());

    // Days; another plan's activity is not found.
    let r = call(
        &app,
        "PATCH",
        &format!("{activities}/{reach}"),
        c,
        Some(json!({"scheduled_date": "2020-01-06"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    for url in [
        format!("{activities}/{company_reach}"),
        format!("{company}/activities/{reach}"),
        format!("{pasta_plan}/activities/{reach}"),
    ] {
        let r = call(
            &app,
            "PATCH",
            &url,
            c,
            Some(json!({"scheduled_date": null})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{url}");
        let r = call(&app, "DELETE", &url, c, None, None).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{url}");
    }

    // The visualization: the product's activities only, no «Блог · Компания» articles.
    let r = call(
        &app,
        "POST",
        &format!("{p}/implementation/blog/articles"),
        c,
        None,
        None,
    )
    .await;
    let article = r.body["articles"][0]["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("{p}/implementation/blog/articles/{article}"),
        c,
        Some(json!({"op": "field", "field": "title", "value": "Как выбрать пиццу"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let viz = format!("{base}/visualization?priority=all");
    let r = call(&app, "GET", &viz, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["bank_total"], 1);
    assert_eq!(r.body["bank"][0]["id"], reach.as_str());
    assert_eq!(r.body["bank"][0]["source"], "activity");
    assert_eq!(r.body["bank"][0]["number"], 1);
    assert_eq!(r.body["coverage"]["total"], 12);
    let r = call(
        &app,
        "GET",
        &format!("{company}/visualization?priority=all"),
        c,
        None,
        None,
    )
    .await;
    let sources: Vec<&str> = r.body["bank"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["source"].as_str().unwrap())
        .collect();
    assert_eq!(sources, ["activity", "article"]);

    // The visualization summary uses the same rows and visibility flags as either product's plan.
    for scope in [&base, &pasta_plan, &company] {
        for priority in ["base", "improve", "scale", "all"] {
            let plan = call(
                &app,
                "GET",
                &format!("{scope}?priority={priority}"),
                c,
                None,
                None,
            )
            .await;
            let viz = call(
                &app,
                "GET",
                &format!("{scope}/visualization?priority={priority}"),
                c,
                None,
                None,
            )
            .await;
            assert_eq!(viz.status, StatusCode::OK);
            let visible: std::collections::BTreeSet<_> = plan.body["directions"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|direction| direction["rows"].as_array().unwrap())
                .filter(|row| row["visible"] == true)
                .map(|row| row["row"].as_str().unwrap())
                .collect();
            let summary: std::collections::BTreeSet<_> = viz.body["summary"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| row["row"].as_str().unwrap())
                .collect();
            assert_eq!(summary, visible, "{scope} {priority}");
            if priority == "all" {
                assert_eq!(summary.len(), if scope == &company { 13 } else { 9 });
            }
        }
    }

    let message = format!("{p}/products/{pizza}/implementation/message");
    for (action, body) in [
        (
            "variant",
            json!({"stage": "consider", "variant": 0, "text": "Реклама пиццы"}),
        ),
        ("choice", json!({"stage": "consider", "variant": 0})),
    ] {
        let saved = call(
            &app,
            "PUT",
            &format!("{message}/{action}"),
            c,
            Some(body),
            None,
        )
        .await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    }
    let monday = chrono::Utc::now()
        .date_naive()
        .week(chrono::Weekday::Mon)
        .first_day();
    let mut ids = Vec::new();
    for topic in ["search_ad", "network_ad"] {
        let r = plan("paid_search", topic).await;
        assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
        let id = r.body["id"].as_str().unwrap().to_owned();
        let scheduled = call(
            &app,
            "PATCH",
            &format!("{activities}/{id}"),
            c,
            Some(json!({"scheduled_date": monday})),
            None,
        )
        .await;
        assert_eq!(
            scheduled.status,
            StatusCode::NO_CONTENT,
            "{:?}",
            scheduled.body
        );
        ids.push(id);
    }
    for (version, status, count) in [("0", "not_needed", 1), ("1", "works", 2)] {
        let r = call(&app, "PUT", &format!("{p}/marketing-system"), c,
            Some(json!({"platform": {}, "infra": [], "channels": [{"key":"direct-rsya","status":status}]})),
            Some(version)).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        for priority in ["base", "improve", "scale", "all"] {
            let r = call(
                &app,
                "GET",
                &format!("{base}/visualization?priority={priority}&week={monday}"),
                c,
                None,
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
            let ids_in_week = r.body["days"][0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| item["id"].as_str().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(
                ids_in_week,
                ids[..count].iter().map(String::as_str).collect::<Vec<_>>(),
                "{priority} {status}"
            );
            if priority == "all" {
                let row = r.body["summary"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| row["row"] == "paid_search")
                    .unwrap();
                assert_eq!(row["planned"], count);
            }
        }
    }

    let r = call(
        &app,
        "DELETE",
        &format!("{activities}/{reach}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["directions"][0]["activities"], json!([]));

    // A deleted product has no plan any more.
    let r = call(
        &app,
        "DELETE",
        &format!("{p}/products/{pasta}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let r = call(&app, "GET", &pasta_plan, c, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Another organization, or a product that is not the project's, sees nothing.
    let other = register(&app, "plan-other@example.com").await;
    let o = Some(other.as_str());
    let r = call(&app, "GET", &base, o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/period"),
        o,
        Some(json!({"count": 3, "unit": "week"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let stranger = format!("{p}/products/{}/implementation/plan", uuid::Uuid::now_v7());
    let r = call(&app, "GET", &stranger, c, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/02-gates-3-5.md «Прогноз и рекомендации Aladdin · Компания»: the recommendations, the forecast note
/// and the confirmations.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn forecasting_company_aladdin(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/forecast/company/aladdin");
    let confirm = format!("{base}/confirm");
    let ids = |body: &Value| -> Vec<String> {
        body["recommendations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_owned())
            .collect()
    };

    // Live «test»: no period, no goal → «Задать период прогноза» · «Уточнить бизнес-цель», «Подтвердить» disabled.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(ids(&r.body), ["set-period", "set-goal"]);
    assert_eq!(r.body["command"], json!(["set-period", "set-goal"]));
    assert_eq!(r.body["forecast"]["metric"], Value::Null);
    assert_eq!(
        r.body["forecast"]["missing"],
        json!({"kind": "period", "why": "days"})
    );
    assert_eq!(r.body["forecast"]["next"], "set-period");
    assert_eq!(r.body["forecast"]["current"], Value::Null);
    // «После корректировок · совместная модель»: the company has no correction, so the joint model is empty.
    let after = &r.body["after"];
    assert_eq!(after["status"], "no_data");
    assert_eq!(after["value"], Value::Null);
    assert_eq!(after["change"], json!({"kind": "unknown"}));
    assert_eq!(after["stages"].as_array().unwrap().len(), 5);
    assert_eq!(
        after["stages"][1],
        json!({"stage": "appeal", "missing": true, "rows": [
            {"metric": "clicks", "unit": "count", "value": null, "change": {"kind": "unknown"}},
            {"metric": "cpc", "unit": "rub", "value": null, "change": {"kind": "unknown"}},
            {"metric": "ctr", "unit": "percent", "value": null, "change": {"kind": "unknown"}}]})
    );
    let first = &r.body["recommendations"][0];
    assert_eq!(first["stage"], "aware");
    assert_eq!(first["kind"], json!({"kind": "set_period", "why": "days"}));
    assert_eq!(first["confirmed"], false);
    assert_eq!(first["can_confirm"], false);
    assert_eq!(
        r.body["recommendations"][1]["kind"],
        json!({"kind": "set_goal", "missing": ["metric", "target"], "deadline": null})
    );
    let r = call(
        &app,
        "POST",
        &confirm,
        c,
        Some(json!({"id": "set-goal"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);

    // A titled blog article without a publication date is checked too.
    let articles = format!("{p}/implementation/blog/articles");
    let r = call(&app, "POST", &articles, c, None, None).await;
    let article = r.body["articles"][0]["id"].as_str().unwrap().to_owned();
    let body = json!({"op": "field", "field": "title", "value": "Как выбрать пиццу"});
    let url = format!("{articles}/{article}");
    let r = call(&app, "PATCH", &url, c, Some(body), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let source = format!("source-publication-[\"article\",\"{article}\"]");
    assert_eq!(ids(&r.body)[2], source);
    assert_eq!(
        r.body["recommendations"][2]["kind"],
        json!({"kind": "article_date", "article": article, "title": "Как выбрать пиццу"})
    );

    // A week starting tomorrow and a lead goal off the period; a product without a budget.
    let period = format!("{p}/forecast/company/period");
    let set = |key: &str, value: String| {
        let (app, url, body) = (&app, period.clone(), json!({"key": key, "value": value}));
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    let r = set("duration", "7".into()).await;
    let today =
        chrono::NaiveDate::parse_from_str(r.body["today"].as_str().unwrap(), "%Y-%m-%d").unwrap();
    let day = |n: i64| {
        (today + chrono::Duration::days(n))
            .format("%Y-%m-%d")
            .to_string()
    };
    set("change", day(0)).await;
    let goal = json!({"description": "155 заявок", "metric": "leads", "target_value": "155", "deadline": day(30)});
    let r = call(&app, "POST", &format!("{p}/goals"), c, Some(goal), None).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let product = json!({"name": "Пицца"});
    call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(product),
        None,
    )
    .await;
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        ids(&r.body),
        [
            "set-goal",
            "load-measurements",
            "measure-outcome",
            source.as_str()
        ]
    );
    assert_eq!(r.body["forecast"]["metric"], "leads");
    assert_eq!(
        r.body["forecast"]["missing"],
        json!({"kind": "product", "name": "Пицца", "gap": "no_budget"})
    );
    assert_eq!(
        r.body["recommendations"][1]["kind"],
        json!({"kind": "load_measurements", "days": 7, "change": day(0),
            "before": {"start": day(-7), "end": day(-1)}, "elapsed": null})
    );
    assert_eq!(
        r.body["recommendations"][2]["kind"],
        json!({"kind": "measure_outcome", "metric": "leads", "leads": true,
            "before": {"start": day(-7), "end": day(-1)}})
    );
    assert_eq!(r.body["recommendations"][0]["can_confirm"], true);

    // «Подтвердить» once; again changes nothing; a different period shows it unconfirmed.
    let body = json!({"id": "load-measurements"});
    let r = call(&app, "POST", &confirm, c, Some(body.clone()), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["recommendations"][1]["confirmed"], true);
    assert_eq!(r.body["recommendations"][1]["can_confirm"], false);
    // A confirmation does not recalculate the joint model.
    assert_eq!(r.body["after"]["status"], "no_data");
    assert_eq!(r.body["after"]["budget"], Value::Null);
    let r = call(&app, "POST", &confirm, c, Some(body), None).await;
    assert_eq!(r.status, StatusCode::OK);
    let r = call(&app, "POST", &confirm, c, Some(json!({"id": "nope"})), None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    set("change", day(1)).await;
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["recommendations"][1]["confirmed"], false);
    set("change", day(0)).await;
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["recommendations"][1]["confirmed"], true);

    // «Сброс подтверждений» withdraws them; resetting nothing is fine.
    let reset = format!("{base}/reset");
    let r = call(&app, "POST", &reset, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["recommendations"][1]["confirmed"], false);
    let r = call(&app, "POST", &reset, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK);

    // Another organization sees nothing.
    let other = register(&app, "aladdin-other@example.com").await;
    let o = Some(other.as_str());
    let r = call(&app, "GET", &base, o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "POST", &reset, o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "POST",
        &confirm,
        o,
        Some(json!({"id": "set-goal"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/03-calendar-reports-tools.md «Маркетинговый календарь событий»: the view, events and their actions,
/// the linked journal task, plans of catalogue occasions, the period note and the Gate 5 counts.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn marketing_calendar_lifecycle(pool: PgPool) {
    use chrono::Datelike;
    let app = app(pool, true);
    let cookie = register(&app, "calendar@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}/calendar");
    let events = format!("{base}/events");
    let product = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Эспрессо"})),
        None,
    )
    .await;
    assert_eq!(product.status, StatusCode::CREATED, "{:?}", product.body);
    let product = product.body["id"].as_str().unwrap().to_owned();

    // The default view: today in the project zone, «Все события», «Квартал».
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["zone"], "Europe/Moscow");
    assert_eq!(r.body["note"], "");
    assert_eq!(r.body["products"][0]["name"], "Эспрессо");
    let view = &r.body["view"];
    assert_eq!(view["scope"], "all");
    assert_eq!(view["range"], "quarter");
    assert_eq!(view["date"], view["today"]);
    assert_eq!(view["overdue_count"], 0);
    let today =
        chrono::NaiveDate::parse_from_str(view["today"].as_str().unwrap(), "%Y-%m-%d").unwrap();
    let day = |n: i64| {
        (today + chrono::Duration::days(n))
            .format("%Y-%m-%d")
            .to_string()
    };
    let r = call(
        &app,
        "GET",
        &format!("{base}?date=2026-13-01"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    let add = async |body: Value| call(&app, "POST", &events, c, Some(body), None).await;
    // «Проверьте название, дату, срок подготовки, платформу и выбранные продукты.»
    for body in [
        json!({"title": " ", "date": day(5), "type": "internal"}),
        json!({"title": "X", "date": day(5), "preparation": day(6), "type": "internal"}),
        json!({"title": "X", "date": day(5), "type": "internal", "tool": "nope"}),
        json!({"title": "X", "date": day(5), "type": "internal", "product_ids": [uuid::Uuid::nil()]}),
        json!({"title": "X", "date": "2026-02-30", "type": "internal"}),
    ] {
        let r = add(body).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
        assert_eq!(r.body["error"]["details"]["field"], "event");
    }
    // An external event needs a checked source.
    let r = add(json!({"title": "Выставка", "date": day(6), "type": "external"})).await;
    assert_eq!(r.body["error"]["details"]["field"], "source");
    let r = add(json!({"title": "Выставка", "date": day(6), "type": "external", "source": "https://example.com/expo",
        "checked": day(0), "geography": "Москва"}))
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);

    let r = add(
        json!({"title": "Запуск акции", "date": day(5), "preparation": day(2), "type": "campaign",
        "tool": "yandex_direct", "format": "Баннер", "details": "Подготовить макеты"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let a = r.body["id"].as_str().unwrap().to_owned();
    let card = async |date: &str, id: &str| {
        let r = call(
            &app,
            "GET",
            &format!("{base}?date={date}&range=day"),
            c,
            None,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        r.body["view"]["day"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["event"]["id"] == id)
            .cloned()
            .unwrap_or(Value::Null)
    };
    let x = card(&day(5), &a).await;
    assert_eq!(x["status"], "planned");
    assert_eq!(x["event"]["preparation"], day(2));
    assert_eq!(x["event"]["tool"], "yandex_direct");
    assert_eq!(x["event"]["type"], "campaign");
    assert_eq!(
        x["event"]["actions"],
        json!(["working", "done", "cancelled", "task"])
    );
    assert_eq!(x["event"]["editable"], true);
    let r = call(
        &app,
        "GET",
        &format!("{base}?date={}&range=day", day(6)),
        c,
        None,
        None,
    )
    .await;
    let ext = r.body["view"]["day"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["event"]["title"] == "Выставка")
        .unwrap()["event"]
        .clone();
    assert_eq!(ext["source"]["href"], "https://example.com/expo");
    assert_eq!(ext["source"]["geography"], "Москва");
    // «Платформа» filters by the tool.
    let r = call(
        &app,
        "GET",
        &format!("{base}?date={}&tool=vk_ads", day(5)),
        c,
        None,
        None,
    )
    .await;
    assert!(
        r.body["view"]["day"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| x["event"]["id"] != a.as_str())
    );
    let r = call(
        &app,
        "GET",
        &format!("{base}?date={}&tool=yandex_direct", day(5)),
        c,
        None,
        None,
    )
    .await;
    assert!(
        r.body["view"]["day"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["event"]["id"] == a.as_str())
    );

    // Edits need the revision the page read.
    let edit = |title: &str, date: String, revision: &Value, extra: Value| {
        let mut body = json!({"title": title, "date": date, "preparation": day(2), "type": "campaign",
            "tool": "yandex_direct", "revision": revision});
        for (k, v) in extra.as_object().unwrap() {
            body[k] = v.clone();
        }
        let (app, uri) = (&app, format!("{events}/{a}"));
        async move { call(app, "PUT", &uri, c, Some(body), None).await }
    };
    let r = edit("Запуск", day(5), &json!("1"), json!({})).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let r = edit(
        "Запуск акции весной",
        day(5),
        &x["event"]["revision"],
        json!({}),
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let r = edit("Повтор", day(5), &x["event"]["revision"], json!({})).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let x = card(&day(5), &a).await;
    assert_eq!(x["event"]["title"], "Запуск акции весной");
    assert_eq!(x["event"]["format"], "");

    // Actions: in work, then a linked task due on the preparation day.
    let act = |action: &str, date: String, revision: &Value| {
        let body = json!({"action": action, "date": date, "revision": revision});
        let (app, uri) = (&app, format!("{events}/{a}/actions"));
        async move { call(app, "POST", &uri, c, Some(body), None).await }
    };
    let r = act("working", day(5), &x["event"]["revision"]).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let r = act("done", day(5), &x["event"]["revision"]).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let x = card(&day(5), &a).await;
    assert_eq!(x["status"], "working");
    let r = act("working", day(5), &x["event"]["revision"]).await;
    assert_eq!(r.body["error"]["details"]["field"], "action");
    let r = act("series", day(5), &x["event"]["revision"]).await;
    assert_eq!(r.body["error"]["details"]["field"], "action");
    let r = act("task", day(5), &x["event"]["revision"]).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let j = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/journal"),
        c,
        None,
        None,
    )
    .await;
    let task = j.body["sections"][0]["tasks"][0].clone();
    assert_eq!(task["task"], "Запуск акции весной");
    assert_eq!(task["date"], day(2));
    let x = card(&day(5), &a).await;
    assert_eq!(x["event"]["task"], task["id"]);
    assert_eq!(x["event"]["actions"], json!(["done", "cancelled"]));
    // A task fixes the date and the owner.
    let r = edit(
        "Запуск акции весной",
        day(4),
        &x["event"]["revision"],
        json!({}),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "date_locked");
    let r = edit(
        "Запуск акции весной",
        day(5),
        &x["event"]["revision"],
        json!({"product_ids": [product]}),
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "owner_locked");
    let r = act("done", day(5), &x["event"]["revision"]).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let x = card(&day(5), &a).await;
    assert_eq!(x["status"], "done");
    assert!(x["event"]["completed_at"].is_string());
    assert_eq!(x["event"]["actions"], json!([]));

    // A yearly event keeps the status of each day.
    let r = add(json!({"title": "Годовщина", "date": day(7), "type": "internal", "yearly": true}))
        .await;
    let y = r.body["id"].as_str().unwrap().to_owned();
    // From 25 December on, the first day itself is already in the next year.
    let first = today + chrono::Duration::days(7);
    let next = first
        .with_year(first.year() + 1)
        .unwrap_or(first + chrono::Duration::days(365))
        .format("%Y-%m-%d")
        .to_string();
    let yx = card(&day(7), &y).await;
    assert_eq!(
        yx["event"]["actions"],
        json!(["working", "done", "cancelled", "series", "task"])
    );
    let act_y = |action: &str, date: String, revision: &Value| {
        let body = json!({"action": action, "date": date, "revision": revision});
        let (app, uri) = (&app, format!("{events}/{y}/actions"));
        async move { call(app, "POST", &uri, c, Some(body), None).await }
    };
    let r = act_y("done", day(7), &yx["event"]["revision"]).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    assert_eq!(card(&day(7), &y).await["status"], "done");
    let yn = card(&next, &y).await;
    assert_eq!(yn["status"], "planned");
    let r = act_y("done", day(8), &yn["event"]["revision"]).await;
    assert_eq!(r.body["error"]["details"]["field"], "action");
    let r = act_y("series", next.clone(), &yn["event"]["revision"]).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let yn = card(&next, &y).await;
    assert_eq!(yn["event"]["actions"], json!([]));
    assert_eq!(yn["event"]["editable"], false);
    let r = act_y("done", next.clone(), &yn["event"]["revision"]).await;
    assert_eq!(r.body["error"]["details"]["field"], "action");

    // Plans of catalogue occasions, per owner; an empty plan is removed.
    let plans = format!("{base}/plans");
    let plan = async |body: Value| call(&app, "PUT", &plans, c, Some(body), None).await;
    let r = plan(json!({"key": "q9__nothing"})).await;
    assert_eq!(r.body["error"]["details"]["field"], "key");
    let r = plan(json!({"key": "q4__unity_day", "product_id": uuid::Uuid::nil()})).await;
    assert_eq!(r.body["error"]["details"]["field"], "product_id");
    let r = plan(json!({"key": "q4__unity_day", "decision": "use", "campaign": "Скидка"})).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let r = plan(json!({"key": "q4__unity_day", "product_id": product, "decision": "use"})).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let unity = format!("{}-11-04", today.year());
    let occasion = async || {
        let r = call(
            &app,
            "GET",
            &format!("{base}?date={unity}&range=day"),
            c,
            None,
            None,
        )
        .await;
        r.body["view"]["day"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["template"]["key"] == "q4__unity_day")
            .cloned()
            .unwrap()
    };
    let o = occasion().await;
    assert_eq!(o["status"], "reference");
    let company = o["template"]["plans"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["owner"].is_null())
        .unwrap()
        .clone();
    assert_eq!(company["stored"], true);
    assert_eq!(company["decision"], "use");
    assert_eq!(company["campaign"], "Скидка");
    let r = plan(json!({"key": "q4__unity_day", "campaign": " "})).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let o = occasion().await;
    assert!(
        o["template"]["plans"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| !(p["owner"].is_null() && p["stored"] == true))
    );

    // «Примечание о периоде».
    let note = format!("{base}/note");
    let r = call(
        &app,
        "PUT",
        &note,
        c,
        Some(json!({"period": "Сезон отпусков"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let r = call(
        &app,
        "PUT",
        &note,
        c,
        Some(json!({"period": "x".repeat(501)})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["note"], "Сезон отпусков");

    // Gate 5: the company calendar over the forecast period (product entries and plans do not count).
    let forecast = format!("/api/projects/{project}/forecast/company");
    for (key, value) in [("duration", "7".to_owned()), ("change", day(30))] {
        let body = json!({"key": key, "value": value});
        let r = call(
            &app,
            "PUT",
            &format!("{forecast}/period"),
            c,
            Some(body),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(&app, "GET", &forecast, c, None, None).await;
    assert_eq!(
        r.body["inputs"]["calendar"],
        json!({"planned": 0, "done": 0})
    );
    let start = r.body["timing"]["after"]["start"]
        .as_str()
        .unwrap()
        .to_owned();
    add(json!({"title": "План", "date": start, "type": "internal"})).await;
    add(json!({"title": "Продукт", "date": start, "type": "internal", "product_ids": [product]}))
        .await;
    let d = add(json!({"title": "Сделано", "date": start, "type": "internal"})).await;
    let d = d.body["id"].as_str().unwrap().to_owned();
    let dx = card(&start, &d).await;
    let body = json!({"action": "done", "date": start, "revision": dx["event"]["revision"]});
    let r = call(
        &app,
        "POST",
        &format!("{events}/{d}/actions"),
        c,
        Some(body),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let r = call(&app, "GET", &forecast, c, None, None).await;
    assert_eq!(
        r.body["inputs"]["calendar"],
        json!({"planned": 1, "done": 1})
    );

    // Other users see nothing.
    let other = register(&app, "calendar-other@example.com").await;
    let o = Some(other.as_str());
    assert_eq!(
        call(&app, "GET", &base, o, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    let body = json!({"title": "X", "date": day(1), "type": "internal"});
    let r = call(&app, "POST", &events, o, Some(body), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let body = json!({"action": "done", "date": day(5), "revision": "1"});
    let r = call(
        &app,
        "POST",
        &format!("{events}/{a}/actions"),
        o,
        Some(body),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &plans,
        o,
        Some(json!({"key": "q4__unity_day"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "PUT", &note, o, Some(json!({"period": ""})), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(
        call(&app, "GET", &base, None, None, None).await.status,
        StatusCode::UNAUTHORIZED
    );
}

/// docs/domain/02-gates-3-5.md «Яндекс Директ / Поиск · Продукт/Услуга»: groups per JTBD, fixation, launch, plan.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_search_build(pool: PgPool) {
    let app = app(pool.clone(), true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let pizza = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(
            json!({"name": "Маргарита", "continuum": "pure_product", "primary_category_id": pizza}),
        ),
        None,
    )
    .await;
    let p = r.body["id"].as_str().unwrap().to_owned();
    let tools = format!("{base}/products/{p}/implementation/paid-tools");
    let search = format!("{base}/products/{p}/implementation/search");

    // Nothing yet: «Не начато», no JTBD, the 30-day basis, «Готово 0 из 18».
    let r = call(&app, "GET", &tools, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["product_name"], "Маргарита");
    assert_eq!(r.body["channels"][0]["key"], "direct-search");
    assert_eq!(r.body["channels"][0]["status"], Value::Null);
    let s = &r.body["search"];
    assert_eq!(s["status"], "not_started");
    assert_eq!(s["jtbd"], json!([]));
    assert_eq!(s["has_semantics"], false);
    assert_eq!(s["metrics"]["period"]["days"], 30);
    assert_eq!(s["metrics"]["period"]["source"], "basis");
    assert_eq!(s["launch"]["count"]["ready"], 0);
    assert_eq!(s["launch"]["count"]["total"], 18);
    assert_eq!(
        s["launch"]["campaign_name"],
        "Яндекс Директ / Поиск - Маргарита"
    );
    assert_eq!(s["plan"]["context"]["time_zone"], "Europe/Moscow");
    assert_eq!(s["plan"]["proposal"]["missing"][0], "dates");
    assert_eq!(s["targeting"].as_array().unwrap().len(), 9);

    // A main JTBD with two phrases and their Gate 1 metrics.
    let r = call(
        &app,
        "POST",
        &format!("{base}/products/{p}/jtbd"),
        c,
        None,
        None,
    )
    .await;
    let main = r.body["id"].as_str().unwrap().to_owned();
    call(
        &app,
        "PATCH",
        &format!("{base}/jtbd/{main}"),
        c,
        Some(
            json!({"situation": "вечером", "desired_action": "поужинать", "result": "не готовить"}),
        ),
        Some("1"),
    )
    .await;
    for (phrase, vol, clicks, budget) in [
        ("пицца на ужин", "1000", "100", "1000"),
        ("пицца маргарита", "500", "10", "500"),
    ] {
        call(
            &app,
            "POST",
            &format!("{base}/products/{p}/demand/phrases"),
            c,
            Some(json!({"value": phrase})),
            None,
        )
        .await;
        call(
            &app,
            "PUT",
            &format!("{base}/products/{p}/demand/assignment"),
            c,
            Some(json!({"key": phrase, "bucket": "primary"})),
            None,
        )
        .await;
        for (metric, value) in [
            ("vol", vol),
            ("forecast_clicks", clicks),
            ("forecast_budget", budget),
        ] {
            let r = call(
                &app,
                "PUT",
                &format!("{base}/products/{p}/demand/metric"),
                c,
                Some(json!({"key": phrase, "metric": metric, "value": value})),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        }
    }

    let today = chrono::Utc::now().date_naive();
    for (phrase, count) in [("пицца на ужин", 250), ("пицца маргарита", 25)]
    {
        let saved = call(&app, "PUT", &format!("{base}/products/{p}/demand/wordstat"), c,
            Some(json!({"key":phrase, "observation":{"source":"wordstat","phrase_key":phrase,"count":count,"region":"Москва","period_start":today - chrono::Duration::days(30),"period_end":today,"query_type":"точный","received_on":today}})), None).await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    }

    // «+ Создать группу объявлений»: an editing group with the JTBD's phrases.
    let r = call(
        &app,
        "POST",
        &format!("{search}/groups"),
        c,
        Some(json!({"jtbd": "primary"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let j = &r.body["search"]["jtbd"][0];
    assert_eq!(j["gate1_phrases"], 2);
    assert_eq!(j["status"], "in_progress");
    let g = &j["groups"][0];
    let group = g["id"].as_str().unwrap().to_owned();
    assert_eq!(g["number"], 1);
    assert_eq!(g["fixed"], false);
    assert_eq!(g["phrase_count"], 2);
    assert_eq!(g["assessment"]["forecast"]["clicks"], 110.0);
    assert_eq!(g["assessment"]["forecast"]["budget"], 1500.0);
    // Group CPC 1500/110 ≈ 13.6; «пицца маргарита» costs 50 → «Переплата».
    let overpaid = g["phrases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["key"] == "пицца маргарита")
        .unwrap();
    assert_eq!(overpaid["cost"]["status"], "overpay");
    assert_eq!(overpaid["slot"], "own");
    assert_eq!(g["readiness"]["ready"], false);
    assert_eq!(g["can_fix"], false);

    assert_eq!(overpaid["frequency"]["band"], "low");
    assert_eq!(overpaid["frequency"]["observation"]["count"], 25);
    let extra = call(
        &app,
        "POST",
        &format!("{search}/groups"),
        c,
        Some(json!({"jtbd":"primary"})),
        None,
    )
    .await;
    assert_eq!(extra.status, StatusCode::OK, "{:?}", extra.body);
    let new_group = extra.body["search"]["jtbd"][0]["groups"][1]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let move_to = |target: &str| format!("{search}/groups/{target}/phrase");
    let moved = call(
        &app,
        "PUT",
        &move_to(&new_group),
        c,
        Some(json!({"key":"пицца маргарита","included":true,"move_from":group})),
        None,
    )
    .await;
    assert_eq!(moved.status, StatusCode::OK, "{:?}", moved.body);
    let moved_groups = &moved.body["search"]["jtbd"][0]["groups"];
    assert_eq!(moved_groups[0]["phrase_count"], 1);
    assert_eq!(moved_groups[1]["phrase_count"], 1);
    assert_eq!(moved_groups[0]["assessment"]["forecast"]["budget"], 1000.0);
    assert_eq!(moved_groups[1]["assessment"]["forecast"]["budget"], 500.0);
    let back = call(
        &app,
        "PUT",
        &move_to(&group),
        c,
        Some(json!({"key":"пицца маргарита","included":true,"move_from":new_group})),
        None,
    )
    .await;
    assert_eq!(back.status, StatusCode::OK, "{:?}", back.body);
    assert_eq!(
        back.body["search"]["jtbd"][0]["groups"][0]["phrase_count"],
        2
    );
    assert_eq!(
        call(
            &app,
            "DELETE",
            &format!("{search}/groups/{new_group}"),
            c,
            None,
            None
        )
        .await
        .status,
        StatusCode::OK
    );

    // Not ready: fixation refused.
    let gu = format!("{search}/groups/{group}");
    let r = call(
        &app,
        "PUT",
        &format!("{gu}/fixed"),
        c,
        Some(json!({"fixed": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);

    // Minus phrases, two complete ads, four callouts.
    let mut edits = vec![
        json!({"op": "minus", "value": "бесплатно"}),
        json!({"op": "ad_add"}),
    ];
    for i in 0..2 {
        edits
            .push(json!({"op": "ad", "index": i, "field": "title", "value": format!("Пицца {i}")}));
        edits
            .push(json!({"op": "ad", "index": i, "field": "text", "value": "Горячая за 30 минут"}));
    }
    for i in 0..4 {
        edits.push(json!({"op": "callout", "index": i, "value": format!("Плюс {i}")}));
    }
    for e in edits {
        let r = call(&app, "PUT", &gu, c, Some(e), None).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(
        &app,
        "PUT",
        &gu,
        c,
        Some(json!({"op": "callout", "index": 0, "value": "x".repeat(26)})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // «Исключить» a phrase for the whole campaign, then «Вернуть» and add it back.
    let r = call(
        &app,
        "PUT",
        &format!("{search}/exclusions"),
        c,
        Some(json!({"key": "пицца маргарита", "excluded": true})),
        None,
    )
    .await;
    assert_eq!(r.body["search"]["excluded"][0]["text"], "пицца маргарита");
    assert_eq!(r.body["search"]["jtbd"][0]["groups"][0]["phrase_count"], 1);
    let r = call(
        &app,
        "PUT",
        &format!("{gu}/phrase"),
        c,
        Some(json!({"key": "пицца маргарита", "included": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    call(
        &app,
        "PUT",
        &format!("{search}/exclusions"),
        c,
        Some(json!({"key": "пицца маргарита", "excluded": false})),
        None,
    )
    .await;
    let r = call(
        &app,
        "PUT",
        &format!("{gu}/phrase"),
        c,
        Some(json!({"key": "пицца маргарита", "included": true})),
        None,
    )
    .await;
    assert_eq!(r.body["search"]["jtbd"][0]["groups"][0]["phrase_count"], 2);
    assert_eq!(r.body["search"]["jtbd"][0]["groups"][0]["can_fix"], true);

    // «Зафиксировать группу»: the campaign and the launch read it.
    let r = call(
        &app,
        "PUT",
        &format!("{gu}/fixed"),
        c,
        Some(json!({"fixed": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let s = &r.body["search"];
    assert_eq!(s["status"], "ready_to_launch");
    assert_eq!(s["jtbd"][0]["groups"][0]["launch_rank"], 1);
    assert_eq!(s["summary"]["groups"], 1);
    assert_eq!(s["metrics"]["budget"], 1500.0);
    // 16 campaign + 21 group checks, then weekly leads, duplicates, phrases and callouts of the group.
    assert_eq!(s["launch"]["count"]["total"], 16 + 21 + 2 + 2);
    assert_eq!(s["launch"]["groups_fixed"], 1);
    // Fixed groups refuse edits and deletion.
    let r = call(
        &app,
        "PUT",
        &gu,
        c,
        Some(json!({"op": "minus", "value": ""})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(&app, "DELETE", &gu, c, None, None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    let launch_viz = format!("{base}/products/{p}/implementation/plan/visualization");
    let before_checks = call(&app, "GET", &launch_viz, c, None, None).await;
    assert_eq!(
        before_checks.status,
        StatusCode::OK,
        "{:?}",
        before_checks.body
    );
    let search_checks = |response: &Value| {
        response["product_paid"]["placements"][0]["launch_checks"]
            .as_array()
            .unwrap()
            .clone()
    };
    let first = format!("group:{group}:1");
    let before = search_checks(&before_checks.body);
    assert!(
        before
            .iter()
            .any(|issue| issue["group_id"] == group && issue["check"] == first)
    );
    // Launch checks: a campaign item and a group item; unknown keys refused.
    for key in ["campaign:1".to_owned(), format!("group:{group}:1")] {
        let r = call(
            &app,
            "PUT",
            &format!("{search}/checks"),
            c,
            Some(json!({"key": key, "checked": true})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(
        &app,
        "PUT",
        &format!("{search}/checks"),
        c,
        Some(json!({"key": "campaign:17", "checked": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    let after_checks = call(&app, "GET", &launch_viz, c, None, None).await;
    let after = search_checks(&after_checks.body);
    assert_eq!(after.len(), before.len() - 2);
    assert!(after.iter().all(|issue| issue["check"] != first));
    assert!(after.iter().any(|issue| issue["group_id"] == group && issue["check"] == format!("group:{group}:2")));
    let paid = &after_checks.body["product_paid"]["placements"];
    assert!(paid[0]["approved"].is_null());
    assert_eq!(paid[0]["launch_ready"], false);
    assert!(
        paid[1]["launch_checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["kind"] == "rsya_goal_check")
    );

    // Settings: a targeting field, the UTM template, the currency; the plan still lacks the campaign dates.
    for (field, value) in [
        ("geography", "Москва"),
        ("utm_template", "utm_source=yandex"),
        ("currency", "rub"),
    ] {
        let r = call(
            &app,
            "PUT",
            &format!("{search}/field"),
            c,
            Some(json!({"field": field, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(
        &app,
        "PUT",
        &format!("{search}/field"),
        c,
        Some(json!({"field": "time_zone", "value": "Mars/Base"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(&app, "GET", &tools, c, None, None).await;
    let s = &r.body["search"];
    assert_eq!(s["targeting"][0]["value"], "Москва");
    assert_eq!(s["launch"]["utm_template"], "utm_source=yandex");
    assert_eq!(s["launch"]["checks"].as_array().unwrap().len(), 2);
    assert_eq!(s["plan"]["context"]["currency"], "RUB");
    assert_eq!(s["plan"]["proposal"]["missing"], json!(["dates"]));
    let r = call(
        &app,
        "PUT",
        &format!("{search}/segment"),
        c,
        Some(json!({"segment_id": project})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // «Дублировать»: an editing copy without phrases; it can be deleted.
    let r = call(&app, "POST", &format!("{gu}/duplicate"), c, None, None).await;
    let groups = r.body["search"]["jtbd"][0]["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[1]["fixed"], false);
    assert_eq!(groups[1]["phrase_count"], 0);
    assert_eq!(groups[1]["ads"][0]["title"], "Пицца 0");
    let copy = groups[1]["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "DELETE",
        &format!("{search}/groups/{copy}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["search"]["jtbd"][0]["groups"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let versions = format!("{search}/plan-versions");
    let r = call(
        &app,
        "POST",
        &versions,
        c,
        Some(json!({"revision": "", "expected_latest": null})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &format!("{search}/plan-period"),
        c,
        Some(json!({"start": "2026-12-13", "end": "2026-12-07"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &format!("{search}/plan-period"),
        c,
        Some(json!({"start": "2026-12-07", "end": "2026-12-13"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["search"]["metrics"]["period"]["days"], 7);

    let r = call(
        &app,
        "PUT",
        &format!("{base}/marketing-system"),
        c,
        Some(
            json!({"platform": {"products": {(p.clone()): "https://shop.example/simvol-2027-koza"}},
            "infra": [], "channels": []}),
        ),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let (project_id, product_id) = (project.parse().unwrap(), p.parse().unwrap());
    guru_db::metrika_company::save(
        &pool,
        project_id,
        &guru_db::metrika_company::Values {
            counter_id: Some("123".to_owned()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    guru_db::product_yandex::save_goal(
        &pool,
        project_id,
        product_id,
        Some(&guru_db::product_yandex::Goal {
            counter: "123".to_owned(),
            id: "456".to_owned(),
            name: "Заказ".to_owned(),
        }),
    )
    .await
    .unwrap();
    for (field, value) in [
        ("attribution_model", "Последний переход"),
        ("vat_mode", "С НДС"),
    ] {
        let r = call(
            &app,
            "PUT",
            &format!("{search}/field"),
            c,
            Some(json!({"field": field, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let checks: Vec<_> = (1..=guru_domain::search_build::CAMPAIGN_LAUNCH_ITEMS)
        .map(|n| format!("campaign:{n}"))
        .chain(guru_domain::search_build::group_check_keys(&group))
        .collect();
    guru_db::product_search::save_checks(&pool, project_id, product_id, &checks)
        .await
        .unwrap();

    let mut approve = None;
    for (step, clicks, budget) in [("first", "300", "3000"), ("refresh", "385.72", "3857.2")] {
        for (phrase, clicks, budget) in [
            ("пицца на ужин", clicks, budget),
            ("пицца маргарита", "128.57", "1285.7"),
        ] {
            for (metric, value) in [("forecast_clicks", clicks), ("forecast_budget", budget)] {
                let r = call(
                    &app,
                    "PUT",
                    &format!("{base}/products/{p}/demand/metric"),
                    c,
                    Some(json!({"key": phrase, "metric": metric, "value": value})),
                    None,
                )
                .await;
                assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
            }
        }

        let r = call(&app, "GET", &tools, c, None, None).await;
        let plan = &r.body["search"]["plan"];
        assert_eq!(plan["approval_missing"], json!([]), "{plan}");
        assert_eq!(plan["goal"]["id"], "456");
        assert_eq!(plan["goal"]["conversion_confirmed"], false);
        assert!(plan.get("draft").is_none());
        let revision = plan["revision"].as_str().unwrap();
        if step == "first" {
            assert_eq!(plan["proposal"]["clicks"], 100.0);
            let input = json!({"revision": revision, "expected_latest": null});
            let r = call(&app, "POST", &versions, c, Some(input.clone()), None).await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
            let plan = &r.body["search"]["plan"];
            assert_eq!(plan["up_to_date"], true);
            let version = plan["approved"].clone();
            assert_eq!(version["snapshot"]["product_id"], p);
            assert_eq!(version["snapshot"]["placement"], "yandex_search");
            assert_eq!(
                version["snapshot"]["landing_url"],
                "https://shop.example/simvol-2027-koza"
            );
            assert_eq!(version["snapshot"]["groups"][0]["id"], group);
            assert_eq!(version["snapshot"]["forecast"]["clicks"], 100.0);
            assert_eq!(version["snapshot"]["goal"]["counter_id"], "123");
            assert_eq!(version["snapshot"]["context"]["currency"], "RUB");
            assert!(version["approved_at"].is_string());
            let plan_viz =
                format!("{base}/products/{p}/implementation/plan/visualization?week=2026-12-07");
            let viz = call(&app, "GET", &plan_viz, c, None, None).await;
            assert_eq!(viz.status, StatusCode::OK, "{:?}", viz.body);
            let paid = &viz.body["product_paid"]["placements"];
            assert_eq!(paid[0]["tool"], "yandex_search");
            assert_eq!(paid[0]["approved"]["amount"], "1000");
            assert_eq!(paid[0]["approved"]["vat_mode"], "С НДС");
            assert_eq!(
                paid[0]["approved"]["overlap"],
                paid[0]["approved"]["period"]
            );
            assert_eq!(paid[1]["tool"], "yandex_rsya");
            assert_eq!(paid[1]["approved"], Value::Null);

            let retry = call(&app, "POST", &versions, c, Some(input.clone()), None).await;
            assert_eq!(retry.status, StatusCode::OK, "{:?}", retry.body);
            assert_eq!(retry.body["search"]["plan"]["approved"], version);
            approve = Some((input, version));
        } else {
            let (old_input, old_version) = approve.take().unwrap();
            assert_eq!(plan["proposal"]["clicks"], 120.0);
            assert_eq!(plan["approved"], old_version);
            assert_eq!(plan["up_to_date"], false);
            let r = call(&app, "POST", &versions, c, Some(old_input), None).await;
            assert_eq!(r.status, StatusCode::CONFLICT);
            let r = call(
                &app,
                "POST",
                &versions,
                c,
                Some(json!({"revision": revision, "expected_latest": old_version["id"]})),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
            assert_ne!(
                r.body["search"]["plan"]["approved"]["id"],
                old_version["id"]
            );
            assert_eq!(
                r.body["search"]["plan"]["approved"]["snapshot"]["forecast"]["clicks"],
                120.0
            );
            let old_id = old_version["id"].as_str().unwrap();
            let version_url = format!("{versions}/{old_id}");
            let r = call(&app, "GET", &version_url, c, None, None).await;
            assert_eq!(r.status, StatusCode::OK);
            assert_eq!(r.body, old_version);
            let wrong_product = version_url.replace(&p, &uuid::Uuid::new_v4().to_string());
            let r = call(&app, "GET", &wrong_product, c, None, None).await;
            assert_eq!(r.status, StatusCode::NOT_FOUND);
            let count: i64 = sqlx::query_scalar(
                "select count(*) from product_paid_plan_versions where product_id = $1 and placement = 'yandex_search'",
            )
            .bind(product_id)
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!(count, 2);
        }
    }

    // «Вернуть в редактирование»: back to editing; the campaign has no fixed group.
    let r = call(
        &app,
        "PUT",
        &format!("{gu}/fixed"),
        c,
        Some(json!({"fixed": false})),
        None,
    )
    .await;
    assert_eq!(r.body["search"]["status"], "not_started");
    assert_eq!(r.body["search"]["jtbd"][0]["status"], "in_progress");

    // Another user sees nothing.
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &tools, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/02-gates-3-5.md «Active tool», «Navigator block statuses»: what the active tool's card shows — the
/// nine «Аналитические разделы» (all «Не начато» without evaluation data), the finance checks, the first tool in
/// catalogue order and the Gate 3 company 5A sources.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_active_tool_card(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/evaluation/tools");

    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    for scope in ["company", "product"] {
        let s = &r.body[scope];
        let blocks: Vec<(&str, &str, bool)> = s["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| {
                (
                    b["block"].as_str().unwrap(),
                    b["status"].as_str().unwrap(),
                    b["counted"].as_bool().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            blocks,
            [
                ("registry", "not_started", false),
                ("setup", "not_started", true),
                ("input", "not_started", true),
                ("ad", "not_started", true),
                ("bridge", "not_started", true),
                ("finance", "not_started", true),
                ("journal", "not_started", true),
                ("compare", "not_started", false),
                ("decision", "not_started", false),
            ]
        );
        assert_eq!(
            s["finance_checks"],
            json!([{"check": "no_ad_reports", "status": "not_started"},
                {"check": "no_business_data", "status": "in_progress"}])
        );
        assert_eq!(s["first_tool"], "yandex_metrika");
    }
    assert_eq!(r.body["product"]["gate3_sources"], json!([]));
    let sources = |body: &Value| -> Vec<(String, String)> {
        body["company"]["gate3_sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                (
                    s["tool"].as_str().unwrap().to_owned(),
                    s["source"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    };
    let all = sources(&r.body);
    assert_eq!(all.len(), 11);
    assert_eq!(all[0], ("email".to_owned(), "email_crm".to_owned()));
    assert_eq!(all[1], ("pr".to_owned(), "pr_publications".to_owned()));

    // Gate 0: Метрика «Не требуется» → GA4 is the first tool of both scopes.
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": {}, "channels": [],
            "infra": [{"key": "yandex-metrika", "status": "not_needed"}]})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["company"]["first_tool"], "google_analytics");
    assert_eq!(r.body["product"]["first_tool"], "google_analytics");
    assert_eq!(sources(&r.body), all);

    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/02-gates-3-5.md «Прогноз · Продукт/Услуга» and «Цикл обучения · Продукт/Услуга»: the product scope
/// (goal and period, budget, checklist, recommendations) and the learning loop (lock, journal, review, close,
/// knowledge base).
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn forecasting_uses_the_saved_weekly_goal_without_a_change_date(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "weekly-forecast@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(json!({"name": "Коза"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let product = r.body["id"].as_str().unwrap();
    let r = call(
        &app,
        "PUT",
        &format!("{p}/products/{product}/goal"),
        c,
        Some(
            json!({"metric": "leads", "mode": "weekly", "start": "2026-12-07",
            "weeks": "2", "target": "10", "budget": "1000"}),
        ),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "GET",
        &format!("{p}/forecast/products/{product}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["plan_context"]["period_source"], "product_goal");
    assert_eq!(
        r.body["timing"]["after"],
        json!({"start":"2026-12-07","end":"2026-12-20"})
    );
    assert_eq!(r.body["timing"]["before"], Value::Null);
    assert_eq!(r.body["inputs"]["budget"], "1000");
    let context = &r.body["plan_context"];
    assert_eq!(context["goal_schedule"]["version"], 1);
    for (field, expected) in [("minimum", 10), ("total", 20)] {
        assert_eq!(
            context["goal_schedule"][field]
                .as_str()
                .unwrap()
                .parse::<rust_decimal::Decimal>()
                .unwrap(),
            rust_decimal::Decimal::from(expected)
        );
    }
    assert_eq!(context["goal_schedule"]["mode"], "weekly");
    let intervals = context["progress"].as_array().unwrap();
    assert_eq!(intervals.len(), 2);
    assert_eq!(
        intervals[0]["period"],
        json!({"start":"2026-12-07","end":"2026-12-13"})
    );
    assert_eq!(
        intervals[1]["period"],
        json!({"start":"2026-12-14","end":"2026-12-20"})
    );
    assert!(intervals.iter().all(|row| row["actual"].is_null()));
    assert_eq!(context["progress_issue"], "no_approved_plan");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn forecasting_product_scope_and_learning_loop(pool: PgPool) {
    let app = app(pool.clone(), true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{p}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let pizza = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(
            json!({"name": "Маргарита", "continuum": "pure_product", "primary_category_id": pizza}),
        ),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let product = r.body["id"].as_str().unwrap().to_owned();
    let base = format!("{p}/forecast/products/{product}");
    let learning = format!("{base}/learning");
    let ids = |body: &Value| -> Vec<String> {
        body["recommendations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_owned())
            .collect()
    };

    // Live «Маргарита»: no period, no goal, every checklist item open, A5 empty.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["goal"]["valid"], false);
    assert_eq!(r.body["inputs"]["budget"], Value::Null);
    let r = call(&app, "GET", &format!("{base}/funnel"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let sources: Vec<&str> = r.body["stages"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["source"].as_str().unwrap())
        .collect();
    assert_eq!(
        sources,
        [
            "product_segment",
            "product_jtbd",
            "product_channels",
            "product_media",
            "product_paid_social"
        ]
    );
    assert_eq!(r.body["stages"][3]["entries"].as_array().unwrap().len(), 3);
    assert_eq!(r.body["stages"][4]["entries"], json!([]));
    let r = call(&app, "GET", &format!("{base}/aladdin"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        ids(&r.body),
        [
            "set-period",
            "set-goal",
            "source-foundation-[\"segments\",\"\"]",
            "source-foundation-[\"jtbd\",\"\"]",
            "source-foundation-[\"positioning\",\"\"]",
            "source-foundation-[\"usp\",\"\"]",
            "source-foundation-[\"offers\",\"\"]"
        ]
    );
    assert_eq!(r.body["command"].as_array().unwrap().len(), 4);
    assert_eq!(
        r.body["recommendations"][2]["kind"],
        json!({"kind": "foundation", "field": "segments"})
    );
    assert_eq!(r.body["recommendations"][4]["stage"], "appeal");
    let r = call(&app, "GET", &learning, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["block"], "no_goal");
    assert_eq!(r.body["forecast"]["niche"], "Пицца");
    assert_eq!(r.body["forecast"]["channel"], "Канал не указан");
    assert_eq!(
        r.body["forecast"]["chain"],
        json!([null, null, null, null, null, null])
    );
    assert_eq!(r.body["locks"], json!([]));
    let hypotheses = json!({"hypotheses": ["", "10 000", "2,5", "3", "", "900"], "decision_plan": "Запустить поиск"});
    let r = call(
        &app,
        "POST",
        &format!("{learning}/lock"),
        c,
        Some(hypotheses.clone()),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    assert_eq!(r.body["error"]["details"]["field"], "no_goal");

    // A week starting tomorrow and a product lead goal for exactly that week with a budget.
    let set = |key: &str, value: String| {
        let (app, url, body) = (
            &app,
            format!("{base}/period"),
            json!({"key": key, "value": value}),
        );
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    let r = set("duration", "7".into()).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let today = r.body["today"].as_str().unwrap().to_owned();
    let r = set("change", today.clone()).await;
    let after = r.body["timing"]["after"].clone();
    let (start, end) = (
        after["start"].as_str().unwrap().to_owned(),
        after["end"].as_str().unwrap().to_owned(),
    );
    let goal = json!({"metric": "leads", "mode": "range", "start": start, "end": end, "target": "40",
                      "budget": "5000", "allowed_cost": "300"});
    let r = call(
        &app,
        "PUT",
        &format!("{p}/products/{product}/goal"),
        c,
        Some(goal),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["goal"]["valid"], true);
    assert_eq!(r.body["goal"]["current"], true);
    assert_eq!(r.body["inputs"]["budget"], "5000");
    assert_eq!(r.body["inputs"]["desired_cpl"], "300");
    // The company sums the budgets of its products for the same period.
    let company = format!("{p}/forecast/company/period");
    call(
        &app,
        "PUT",
        &company,
        c,
        Some(json!({"key": "duration", "value": "7"})),
        None,
    )
    .await;
    let r = call(
        &app,
        "PUT",
        &company,
        c,
        Some(json!({"key": "change", "value": today})),
        None,
    )
    .await;
    assert_eq!(r.body["inputs"]["budget"], "5000");
    let r = call(&app, "GET", &format!("{base}/aladdin"), c, None, None).await;
    let shown = ids(&r.body);
    assert!(
        !shown.iter().any(|i| i == "set-goal" || i == "set-budget"),
        "{shown:?}"
    );
    // A goal budget alone is no correction: the joint model needs a measured baseline and a larger plan budget.
    assert_eq!(r.body["after"]["status"], "no_data");
    assert_eq!(r.body["after"]["budget"], Value::Null);
    // The product confirmations are its own.
    let r = call(
        &app,
        "POST",
        &format!("{base}/aladdin/confirm"),
        c,
        Some(json!({"id": shown[0]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["recommendations"][0]["confirmed"], true);
    let r = call(
        &app,
        "GET",
        &format!("{p}/forecast/company/aladdin"),
        c,
        None,
        None,
    )
    .await;
    assert!(
        r.body["recommendations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["confirmed"] == false)
    );
    let r = call(
        &app,
        "POST",
        &format!("{base}/aladdin/reset"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["recommendations"][0]["confirmed"], false);

    // «1. Фиксация до запуска».
    let r = call(&app, "GET", &learning, c, None, None).await;
    assert_eq!(r.body["block"], Value::Null);
    assert_eq!(r.body["goal"]["target"], 40.0);
    assert_eq!(r.body["forecast"]["chain"][0]["p50"], 5000.0);
    let bad = json!({"hypotheses": ["", "", "120", "", "", ""]});
    let r = call(
        &app,
        "POST",
        &format!("{learning}/lock"),
        c,
        Some(bad),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    assert_eq!(r.body["error"]["details"]["field"], "rate_over");
    assert_eq!(
        r.body["error"]["message"],
        "«CTR» не может быть больше 100%."
    );
    let r = call(
        &app,
        "POST",
        &format!("{learning}/lock"),
        c,
        Some(hypotheses.clone()),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let lock = &r.body["locks"][0];
    assert_eq!(lock["intact"], true);
    assert_eq!(lock["ended"], false);
    assert_eq!(lock["review"], Value::Null);
    assert_eq!(lock["lock"]["chain"][2]["hypothesis"], 0.025);
    assert_eq!(lock["lock"]["decision_plan"], "Запустить поиск");
    assert_eq!(lock["lock"]["period"], after);
    let lock_id = lock["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{learning}/lock"),
        c,
        Some(hypotheses),
        None,
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "duplicate");

    // «2. Журнал исполнения».
    let journal = format!("{learning}/{lock_id}/journal");
    let r = call(
        &app,
        "POST",
        &journal,
        c,
        Some(json!({"clicks": "много"})),
        None,
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "journal_number");
    let r = call(&app, "POST", &journal, c, Some(json!({})), None).await;
    assert_eq!(r.body["error"]["details"]["field"], "journal_empty");
    let entry = json!({"spend": "1 500", "goal_ok": "no", "leads": "0", "external": "Сезон"});
    let r = call(&app, "POST", &journal, c, Some(entry), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["locks"][0]["journal"][0]["entry"]["spend"], 1500.0);
    assert_eq!(r.body["locks"][0]["journal"][0]["entry"]["goal_ok"], "no");
    let close = format!("{learning}/{lock_id}/close");
    let r = call(&app, "POST", &close, c, Some(json!({"changed": ""})), None).await;
    assert_eq!(r.body["error"]["details"]["field"], "not_ended");

    // A past period (edited behind the API: the integrity warning shows) opens «3–5» and «Закрыть цикл».
    sqlx::query(
        "update forecast_learning_locks
            set lock = jsonb_set(jsonb_set(lock, '{period,start}', '\"2026-01-01\"'), '{period,end}', '\"2026-01-07\"')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let r = call(&app, "GET", &learning, c, None, None).await;
    let lock = &r.body["locks"][0];
    assert_eq!(lock["intact"], false);
    assert_eq!(lock["ended"], true);
    assert_eq!(lock["review"]["diagnosis"]["miss"], "measurement");
    assert_eq!(lock["review"]["decision"]["kind"], "fix_measurement");
    let r = call(
        &app,
        "POST",
        &close,
        c,
        Some(json!({"changed": "Починили цель"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["locks"][0]["closed"]["changed"], "Починили цель");
    assert_eq!(r.body["knowledge"][0]["niche"], "Пицца");
    assert_eq!(r.body["knowledge"][0]["cycles"], 1);
    assert_eq!(
        r.body["knowledge"][0]["misses"],
        json!([{"miss": "measurement", "count": 1}])
    );
    let r = call(&app, "POST", &close, c, Some(json!({})), None).await;
    assert_eq!(r.body["error"]["details"]["field"], "closed");
    let r = call(
        &app,
        "POST",
        &journal,
        c,
        Some(json!({"note": "ещё"})),
        None,
    )
    .await;
    assert_eq!(r.body["error"]["details"]["field"], "closed");

    // Another project's product is not found.
    let stranger = format!("{p}/forecast/products/{}/learning", uuid::Uuid::now_v7());
    let r = call(&app, "GET", &stranger, c, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let other = register(&app, "other@example.com").await;
    let r = call(&app, "GET", &learning, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/02-gates-3-5.md «Логика формирования · факты сообщения»: «Стратегическая основа», «Исходные данные и
/// источники» and «Сверка с 10 вопросами маркетинга» for the company and a product.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn implementation_message_logic(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let p = format!("/api/projects/{project}");
    let base = format!("{p}/implementation/message/logic");
    let ids = |list: &Value| -> Vec<String> {
        list.as_array()
            .unwrap()
            .iter()
            .map(|f| f["id"].as_str().unwrap().to_owned())
            .collect()
    };

    // Nothing filled: the strategy rows are empty, everything else is a source without data.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        ids(&r.body["strategy"]),
        ["brand", "goal", "audience", "difference", "offer", "action"]
    );
    assert_eq!(r.body["strategy"][0]["status_label"], "Нет данных");
    // Gate 2 checks with services still to do are sources from the start.
    assert_eq!(ids(&r.body["sources"]), ["lead_check", "metric_check"]);
    assert_eq!(r.body["sources"][0]["value"], "Тест пока не подтверждён.");
    assert_eq!(r.body["sources"][0]["gate"], "traffic-readiness");
    assert!(ids(&r.body["missing"]).contains(&"site_offer".to_owned()));
    assert_eq!(r.body["review"].as_array().unwrap().len(), 10);
    assert_eq!(r.body["review"][0]["verdict"], "unconfirmed");
    assert_eq!(
        r.body["review"][0]["answer"],
        "В источниках этого контекста нет ответа."
    );

    // A described segment, an offer for it and a brand purpose: the single binding fills the offer facts.
    let r = call(
        &app,
        "PUT",
        &format!("{p}/brand-purpose"),
        c,
        Some(json!({"unified": "Кормить вкусно", "functional": "Сытно и быстро"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let seg = call(
        &app,
        "POST",
        &format!("{p}/segments"),
        c,
        Some(json!({})),
        None,
    )
    .await;
    let seg_id = seg.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("{p}/segments/{seg_id}"),
        c,
        Some(json!({"unified": "Семьи с детьми", "need_response": "Быстрый ужин"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let offer = call(&app, "POST", &format!("{p}/offers"), c, None, None).await;
    let offer_id = offer.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("{p}/offers/{offer_id}"),
        c,
        Some(json!({"segment_id": seg_id, "unified": "Пицца за 30 минут",
            "rational": "Доставка за 30 минут", "cta_primary": "Заказать"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let strategy = &r.body["strategy"];
    let row = |id: &str| {
        strategy
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == id)
            .cloned()
            .unwrap()
    };
    assert_eq!(row("brand")["label"], "Цель бренда · Компания");
    assert_eq!(row("brand")["value"], "Кормить вкусно");
    assert_eq!(row("brand")["gate"], "starting-point");
    assert_eq!(row("brand")["gate_number"], 0);
    assert_eq!(row("audience")["label"], "Сегмент компании");
    assert_eq!(row("audience")["value"], "Семьи с детьми");
    assert_eq!(row("audience")["status_label"], "Гипотеза");
    assert_eq!(row("offer")["value"], "Пицца за 30 минут");
    assert_eq!(row("action")["value"], "Заказать");
    let sources = &r.body["sources"];
    assert_eq!(
        ids(sources),
        ["problem", "result", "benefit", "lead_check", "metric_check"]
    );
    assert_eq!(sources[0]["status_label"], "Гипотеза · Гипотеза");
    assert_eq!(sources[0]["preview"], "Быстрый ужин");
    assert_eq!(r.body["review"][0]["verdict"], "partial");
    assert_eq!(
        r.body["review"][0]["answer"],
        "Потребность аудитории компании · Быстрый ужин"
    );
    assert_eq!(r.body["review"][0]["sources"][0]["id"], "problem");

    // A product: its foundation sits above «Цель бренда» and «Цели компании».
    let created = call(
        &app,
        "POST",
        &format!("{p}/products"),
        c,
        Some(json!({"name": "Маргарита"})),
        None,
    )
    .await;
    let pizza = created.body["id"].as_str().unwrap().to_owned();
    let product = format!("{p}/products/{pizza}/implementation/message/logic");
    let r = call(&app, "GET", &product, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(ids(&r.body["strategy"]), ["brand", "goal"]);
    assert_eq!(r.body["strategy"][0]["value"], "Кормить вкусно");
    let missing = ids(&r.body["missing"]);
    for id in ["problem", "result", "price", "ltv", "repeat", "route"] {
        assert!(missing.contains(&id.to_owned()), "{id}: {missing:?}");
    }
    // The «Цель» step of «Яндекс Метрика · Продукт/Услуга» feeds the analytics check (live: shown unconfirmed).
    let sources = ids(&r.body["sources"]);
    assert!(sources.contains(&"metric_check".to_owned()), "{sources:?}");
    let offer = call(
        &app,
        "POST",
        &format!("{p}/products/{pizza}/offers"),
        c,
        None,
        None,
    )
    .await;
    let offer_id = offer.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("{p}/product-offers/{offer_id}"),
        c,
        Some(json!({"unified": "Маргарита за 499 ₽", "rational": "Тонкое тесто"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &product, c, None, None).await;
    assert_eq!(ids(&r.body["sources"])[0], "benefit");
    assert_eq!(
        r.body["sources"][0]["label"],
        "Рациональный аргумент продукта"
    );
    let q8 = &r.body["review"][7];
    assert_eq!(q8["label"], "Маркетинговая гипотеза и измеримый результат");
    assert!(
        q8["answer"]
            .as_str()
            .unwrap()
            .contains("Оффер продукта · Маргарита за 499 ₽"),
        "{q8:?}"
    );

    // Other organizations see nothing; unknown products are not found.
    let other = register(&app, "other@example.com").await;
    let o = Some(other.as_str());
    assert_eq!(
        call(&app, "GET", &base, o, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "GET", &product, o, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    let unknown =
        format!("{p}/products/00000000-0000-0000-0000-000000000000/implementation/message/logic");
    assert_eq!(
        call(&app, "GET", &unknown, c, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "GET", &base, None, None, None).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn implementation_product_message_card_sources(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let root = format!("/api/projects/{project}");
    let add_product = |name| {
        let app = &app;
        let url = format!("{root}/products");
        async move {
            let r = call(
                app,
                "POST",
                &url,
                c,
                Some(json!({"name": name, "continuum": "pure_product"})),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
            r.body["id"].as_str().unwrap().to_owned()
        }
    };
    let product = add_product("Символ года").await;
    let another = add_product("Другой товар").await;
    let card = format!("{root}/site-audit/product-pages/{product}");
    let message = format!("{root}/products/{product}/implementation/message");
    let logic = format!("{message}/logic");
    let stage = |r: &Value| r["stages"][1].clone();
    let source = |r: &Value, group: &str, id: &str| {
        r[group]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == id)
            .unwrap()
            .clone()
    };

    let response = call(&app, "GET", &logic, c, None, None).await;
    for id in ["price", "product_card_description", "result", "proof"] {
        let row = source(&response.body, "missing", id);
        assert_eq!(row["value"], "");
        assert_eq!(row["gate"], "analytics");
        assert_ne!(row["preview"], "Нет данных");
    }
    for id in [&product, &another] {
        let result = call(
            &app,
            "POST",
            &format!("{root}/site-audit/product-pages/{id}"),
            c,
            None,
            None,
        )
        .await;
        assert!(result.status.is_success(), "{:?}", result.body);
    }
    let field = |key, value| {
        let app = &app;
        let url = format!("{card}/fields");
        async move {
            let r = call(
                app,
                "PATCH",
                &url,
                c,
                Some(json!({"key": key, "value": value})),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        }
    };
    let description = "Цветная коза и Пушинка — по 5 000 ₽. Снежная королева, 90 см — 30 000 ₽. Снежное семейство — 40 000 ₽ за три фигуры. Каждый вариант можно заказать отдельно. Состав комплекта согласуйте перед заказом.";
    field("price", "5 000 ₽").await;
    field("short_description", description).await;
    field("meaning_text", "Украшение для зимнего интерьера").await;
    field("delivery_description", "Самовывоз по согласованию").await;
    let response = call(&app, "GET", &logic, c, None, None).await;
    let price = source(&response.body, "sources", "price");
    assert_eq!(price["value"], "5 000 ₽");
    assert_eq!(price["status"], "confirmed");
    let context = source(&response.body, "sources", "product_card_description");
    assert_eq!(context["value"], description);
    assert_eq!(context["full_text"], true);
    for (id, value) in [
        ("result", "Украшение для зимнего интерьера"),
        ("proof", "Самовывоз по согласованию"),
    ] {
        let row = source(&response.body, "sources", id);
        assert_eq!(row["value"], value);
        assert_eq!(row["status"], "hypothesis");
        assert!(
            row["status_label"]
                .as_str()
                .unwrap()
                .contains("Требует пересмотра")
        );
    }
    let other = call(
        &app,
        "GET",
        &format!("{root}/products/{another}/implementation/message/logic"),
        c,
        None,
        None,
    )
    .await;
    for id in ["price", "product_card_description", "result", "proof"] {
        assert_eq!(source(&other.body, "missing", id)["value"], "");
    }

    let put = |suffix, input| {
        let app = &app;
        let url = format!("{message}/{suffix}");
        async move {
            let r = call(app, "PUT", &url, c, Some(input), None).await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
            r.body
        }
    };
    let choice = json!({"stage": "consider", "variant": 1});
    let manual = "Мой текст: цветная коза за 5 000 ₽";
    put(
        "variant",
        json!({"stage": "consider", "variant": 1, "text": manual}),
    )
    .await;
    assert_eq!(
        stage(&put("choice", choice.clone()).await)["price_review_required"],
        false
    );
    field("short_description", "Текст изменён, цена прежняя").await;
    let current = call(&app, "GET", &message, c, None, None).await;
    assert_eq!(stage(&current.body)["price_review_required"], false);

    field("price", "6 000 ₽").await;
    let response = call(&app, "GET", &logic, c, None, None).await;
    assert_eq!(
        source(&response.body, "sources", "price")["value"],
        "6 000 ₽"
    );
    let current = stage(
        &put(
            "variant",
            json!({"stage": "consider", "variant": 0, "text": "Другой текст"}),
        )
        .await,
    );
    assert_eq!(current["price_review_required"], true);
    assert_eq!(current["selected"], 1);
    assert_eq!(current["variants"][1]["text"], manual);
    assert_eq!(
        stage(&put("choice", choice.clone()).await)["price_review_required"],
        false
    );

    field("price", " ").await;
    let response = call(&app, "GET", &logic, c, None, None).await;
    assert_eq!(source(&response.body, "missing", "price")["value"], "");
    let current = call(&app, "GET", &message, c, None, None).await;
    assert_eq!(stage(&current.body)["price_review_required"], true);
    assert_eq!(
        stage(&put("choice", choice).await)["price_review_required"],
        false
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_demand_import_and_card_candidates(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(json!({"name": "Маргарита", "continuum": "pure_product"})),
        None,
    )
    .await;
    let product = r.body["id"].as_str().unwrap().to_owned();
    let uri = format!("{base}/products/{product}/demand");
    let keywords = format!("{base}/products/{product}/keywords");

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    // «Кандидаты из карточки» is there for every product; without a «Карточка товара» nothing to generate from.
    assert_eq!(r.body["card"]["can_generate"], false);
    assert_eq!(r.body["card"]["keywords"], json!([]));
    assert_eq!(r.body["last_import"], Value::Null);

    // A confirmed Gate 0 phrase.
    let r = call(&app, "POST", &keywords, c, None, None).await;
    let id = r.body["id"].as_str().unwrap().to_owned();
    call(
        &app,
        "PATCH",
        &format!("{base}/keywords/{id}"),
        c,
        Some(json!({"value": "Маргарита с доставкой"})),
        Some("1"),
    )
    .await;

    // An empty file.
    let import = format!("{uri}/import");
    let r = call(
        &app,
        "POST",
        &import,
        c,
        Some(json!({"file_name": "empty.csv", "rows": [["", " "]], "filter": "all"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);

    // A phrase not in the list is stored as «Новая из импорта» (no keyword draft); the known one keeps its text.
    let rows = json!([
        ["Прогноз"],
        [
            "Фраза",
            "Показы в месяц",
            "Количество запросов",
            "Цена клика"
        ],
        ["маргарита с доставкой", "100", "40", ""],
        ["пицца на дом", "50", "5", "30 ₽"],
        ["плохая", "много", "1", "1"],
        ["Итого", "150", "45", ""]
    ]);
    let r = call(
        &app,
        "POST",
        &import,
        c,
        Some(json!({"file_name": "wordstat.csv", "rows": rows, "filter": "all"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let last = &r.body["last_import"];
    assert_eq!(last["file_name"], "wordstat.csv");
    assert_eq!(
        (last["matched"].as_i64(), last["created"].as_i64()),
        (Some(1), Some(1))
    );
    let reasons: Vec<&str> = last["unmatched"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["reason"].as_str().unwrap())
        .collect();
    assert_eq!(reasons, ["metadata", "header", "total", "invalid_metrics"]);
    let phrases = r.body["phrases"].as_array().unwrap();
    assert_eq!(phrases.len(), 2);
    assert_eq!(phrases[0]["phrase"], "Маргарита с доставкой");
    assert_eq!(phrases[0]["stored"], true);
    assert_eq!(phrases[0]["values"], json!(["100", "40", "", "", "", ""]));
    assert_eq!(phrases[1]["phrase"], "пицца на дом");
    assert_eq!(phrases[1]["values"][3], "30 ₽");
    assert_eq!(phrases[0]["new_from_import"], false);
    assert_eq!(
        (&phrases[1]["new_from_import"], &phrases[1]["membership"]),
        (&json!(true), &json!("neither"))
    );
    let r = call(&app, "GET", &keywords, c, None, None).await;
    assert_eq!(r.body["keywords"].as_array().unwrap().len(), 1);

    // An empty cell keeps the stored value.
    let r = call(
        &app,
        "POST",
        &import,
        c,
        Some(json!({"file_name": "b.csv", "rows": [["Фраза", "Показы в месяц", "Количество запросов"], ["пицца на дом", "", "6"], ["Маргарита с доставкой", "7", ""]]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["phrases"][0]["values"][0], "7");
    assert_eq!(r.body["phrases"][0]["values"][1], "40");
    assert_eq!(r.body["phrases"][1]["values"][0], "50");
    assert_eq!(r.body["phrases"][1]["values"][1], "6");
    assert_eq!(r.body["last_import"]["matched"], 2);

    // With a «Карточка товара» the candidates live there.
    let page = format!("{base}/site-audit/product-pages/{product}");
    let r = call(&app, "POST", &page, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    call(
        &app,
        "PATCH",
        &format!("{page}/fields"),
        c,
        Some(json!({"key": "meaning_text", "value": "Тонкое тесто и моцарелла"})),
        None,
    )
    .await;
    let r = call(&app, "GET", &uri, c, None, None).await;
    let card = &r.body["card"];
    assert_eq!(card["keywords"], json!([]));
    assert_eq!(card["can_generate"], true);
    assert_eq!(card["last_generation_added"], Value::Null);

    let r = call(&app, "POST", &format!("{uri}/card/generate"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let card = &r.body["card"];
    let generated = card["keywords"].as_array().unwrap();
    assert!(
        generated
            .iter()
            .any(|k| k["value"] == "тонкое тесто моцарелла" && k["source"] == "generated"),
        "{generated:?}"
    );
    assert_eq!(card["last_generation_added"], generated.len());
    assert_eq!(card["total"], generated.len());
    assert_eq!(card["confirmed"], 0);
    // A second run adds nothing.
    let r = call(&app, "POST", &format!("{uri}/card/generate"), c, None, None).await;
    assert_eq!(r.body["card"]["last_generation_added"], 0);

    // Confirming a card candidate puts it into the list with the «Gate 1» source; edits use the keyword routes.
    let first = generated[0]["id"].as_str().unwrap().to_owned();
    let first_value = generated[0]["value"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{base}/keywords/{first}/confirm"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["card"]["confirmed"], 1);
    let confirmed = r.body["phrases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["phrase"] == first_value.as_str())
        .unwrap()
        .clone();
    assert_eq!(confirmed["sources"], json!(["card"]));
    // The Gate 0 list does not show card rows.
    let r = call(&app, "GET", &keywords, c, None, None).await;
    assert_eq!(r.body["keywords"].as_array().unwrap().len(), 1);

    // An import from an additional JTBD tab puts the file's phrases there; they leave the card list.
    let jtbd = format!("{base}/products/{product}/jtbd");
    call(&app, "POST", &jtbd, c, None, None).await;
    let r = call(&app, "POST", &jtbd, c, None, None).await;
    let extra = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &import,
        c,
        Some(json!({
            "file_name": "group.csv",
            "rows": [["Фраза", "Показы в месяц"], ["маргарита в москве", "12"], [first_value, "3"]],
            "filter": format!("additional:{extra}")
        })),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["last_import"]["created"], 1);
    let bucket = |body: &Value, phrase: &str| {
        body["phrases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["phrase"] == phrase)
            .map(|p| p["bucket"].clone())
            .unwrap()
    };
    assert_eq!(
        bucket(&r.body, "маргарита в москве"),
        format!("additional:{extra}")
    );
    assert_eq!(bucket(&r.body, &first_value), format!("additional:{extra}"));
    let card_values: Vec<&str> = r.body["card"]["keywords"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k["value"].as_str().unwrap())
        .collect();
    assert!(!card_values.contains(&"маргарита в москве"));
    assert!(!card_values.contains(&first_value.as_str()));
    assert_eq!(r.body["card"]["confirmed"], 0);

    // «+ Добавить вручную» and the phrase file import.
    let r = call(&app, "POST", &format!("{uri}/card"), c, None, None).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    assert_eq!(
        (&r.body["source"], &r.body["status"]),
        (&json!("manual"), &json!("confirmed"))
    );
    let card_import = format!("{uri}/card/import");
    let r = call(
        &app,
        "POST",
        &card_import,
        c,
        Some(json!({"mode": "add", "rows": [["phrase", "source", "status"], ["пицца с ананасом", "manual", "confirmed"], ["Пицца на дом", "manual", "confirmed"]]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let card = r.body["card"]["keywords"].as_array().unwrap();
    let added = card
        .iter()
        .find(|k| k["value"] == "пицца с ананасом")
        .unwrap();
    assert_eq!(
        (&added["source"], &added["status"]),
        (&json!("manual"), &json!("confirmed"))
    );
    // «пицца на дом» is only in the analysis (the import made no Gate 0 draft), so the card list takes it.
    assert!(card.iter().any(|k| k["value"] == "Пицца на дом"));
    let r = call(
        &app,
        "POST",
        &card_import,
        c,
        Some(json!({"mode": "replace", "rows": [["тесто на закваске"]]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let card = &r.body["card"];
    assert_eq!(card["keywords"].as_array().unwrap().len(), 1);
    assert_eq!(card["keywords"][0]["status"], "draft");
    assert_eq!(card["last_generation_added"], Value::Null);
    let r = call(
        &app,
        "POST",
        &card_import,
        c,
        Some(json!({"mode": "add", "rows": [[""]]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Without a page there is no card list to write to; other projects see nothing.
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(json!({"name": "Пепперони", "continuum": "pure_product"})),
        None,
    )
    .await;
    let bare = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{base}/products/{bare}/demand/card/generate"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let stranger = register(&app, "stranger@example.com").await;
    let r = call(
        &app,
        "POST",
        &import,
        Some(stranger.as_str()),
        Some(json!({"file_name": "x.csv", "rows": [["a", "1"]]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Стратегическая основа · Компания» → «Оффер и CTA · Компания»: each offer row
/// carries its version history (oldest first), scoped to the caller's project.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_foundation_offer_history(pool: PgPool) {
    let db = pool.clone();
    let app = app(pool, true);
    let cookie = register(&app, "history@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let foundation = format!("/api/projects/{project}/company-foundation");
    let base = format!("/api/projects/{project}/offers");

    let id = call(&app, "POST", &base, c, None, None).await.body["id"]
        .as_str()
        .unwrap()
        .to_string();
    let r = call(&app, "GET", &foundation, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["offers"][0]["history"], json!([]));

    let uri = format!("{base}/{id}");
    let body = json!({"rational": "доставка", "unified": "Гарантия — или вернём деньги", "cta_primary": "Купить"});
    let r = call(&app, "PATCH", &uri, c, Some(body), Some("1")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    sqlx::query(
        "update company_offer_versions set approved_at = approved_at - interval '11 minutes'",
    )
    .execute(&db)
    .await
    .unwrap();
    let body = json!({"rational": "доставка", "unified": "Удовлетворение гарантировано", "cta_primary": "Купить"});
    call(&app, "PATCH", &uri, c, Some(body), Some("2")).await;

    let r = call(&app, "GET", &foundation, c, None, None).await;
    let history = r.body["offers"][0]["history"].as_array().unwrap().clone();
    let view: Vec<(&str, &str, &str, &str)> = history
        .iter()
        .map(|v| {
            (
                v["field"].as_str().unwrap(),
                v["value"].as_str().unwrap(),
                v["origin"].as_str().unwrap(),
                v["rational"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        view,
        [
            (
                "unified",
                "Гарантия — или вернём деньги",
                "gate0",
                "доставка"
            ),
            ("cta_primary", "Купить", "gate0", ""),
            (
                "unified",
                "Удовлетворение гарантировано",
                "gate0",
                "доставка"
            ),
        ]
    );

    let other = register(&app, "history-other@example.com").await;
    assert_eq!(
        call(&app, "GET", &foundation, Some(other.as_str()), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

/// docs/domain/05-navigator.md «Catalog», «Readiness of a step», «Quick routes»: the navigator reads the sidebar's
/// unit statuses and saves nothing.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn navigator_routes_and_quick_paths(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "navigator@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/navigator");

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let directions = r.body["directions"].as_array().unwrap();
    assert_eq!(directions.len(), 3);
    let goals: Vec<&Value> = directions
        .iter()
        .flat_map(|d| d["goals"].as_array().unwrap())
        .collect();
    assert_eq!(goals.len(), 38);
    let steps: usize = goals
        .iter()
        .map(|g| g["company"]["steps"].as_array().unwrap().len())
        .sum();
    assert_eq!(steps, 101);
    assert!(goals.iter().all(|g| g["product"].is_null()));
    // «Бизнес-цели»: the project name puts «Базовые сведения» in progress; «Текущие результаты» opens the passport
    // block, which has no status of its own.
    let business = &goals[0]["company"];
    assert_eq!(business["steps"][0]["state"], "open");
    assert_eq!(business["steps"][0]["status"], "in_progress");
    assert_eq!(business["steps"][0]["open"], "basic-info");
    assert_eq!(business["steps"][3]["state"], "no_source");
    assert_eq!(business["steps"][3]["open"], "passport-metrics");
    assert_eq!(business["current"], 0);
    assert_eq!(business["total"], 3);
    assert_eq!(business["complete"], false);
    // «Компания целиком» = the sidebar's company steps: 7 + 15 + 14 + 13 + 6 + 6 (61, as live).
    assert_eq!(r.body["company_path"]["total"], 61);
    assert_eq!(r.body["company_path"]["next"], 0);
    assert_eq!(r.body["company_path"]["steps"][0]["key"], "basic-info");
    // «Вне расчёта»: «Текущее состояние маркетинговой системы» and five Gate 1 cards.
    assert_eq!(r.body["out_of_scope"].as_array().unwrap().len(), 6);
    assert!(r.body["product_path"].is_null());
    // «Что заполнить · Не хватает:» (05 «What blocks readiness»): one entry per company step of Gates 0–3.
    let missing = r.body["missing"].as_array().unwrap();
    assert_eq!(missing.len(), 7 + 15 + 14 + 13);
    let of = |key: &str| missing.iter().find(|m| m["key"] == key).unwrap();
    let goal = of("project-goal");
    assert_eq!(goal["blocking"], false);
    let fields: Vec<&Value> = goal["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| &i["field"])
        .collect();
    assert_eq!(
        fields,
        [
            "description",
            "metric",
            "target_value",
            "deadline",
            "budget",
            "allowed_cost"
        ]
    );
    assert_eq!(of("basic-info")["items"][0]["kind"], "block");
    assert_eq!(of("company-domain")["items"][0]["kind"], "site_check");
    assert_eq!(of("site-audit:footer")["note"], "footer_undecided");
    assert_eq!(of("site-audit:footer")["blocking"], true);
    assert_eq!(of("message")["note"], "needs_decision");
    let service = &of("tool:pr_publications")["items"][0];
    assert_eq!(service["kind"], "field");
    assert_eq!(service["field"], "service");
    assert_eq!(service["filled"], false);
    let ga4 = of("company-ga4")["items"].as_array().unwrap();
    assert_eq!(ga4[0]["kind"], "step");
    assert_eq!(ga4[0]["number"], 1);

    // A product's routes and «Продукт или услуга целиком».
    let product = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Эфиопия"})),
        None,
    )
    .await;
    let pid = product.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "GET",
        &format!("{uri}?product_id={pid}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let direct = r.body["directions"][1]["goals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["key"] == "direct")
        .unwrap();
    let route = &direct["product"];
    assert_eq!(route["steps"].as_array().unwrap().len(), 8);
    assert_eq!(route["steps"][0]["state"], "no_source");
    assert_eq!(route["steps"][1]["state"], "open");
    // «Собрать поисковую кампанию» opens the product «Поиск» card (a Gate 3 unit).
    assert_eq!(route["steps"][3]["state"], "open");
    assert_eq!(route["steps"][3]["open"], "direct-search");
    assert_eq!(route["current"], 1);
    // Product units: Gate 0 product block, Gate 1 page + demand + comparison + unit economics, 6 Gate 2 services,
    // the product message and 5 campaigns of Gate 3, the 6 Gate 4 blocks, the 5 stages and «Прогноз» of Gate 5 (29, as
    // live).
    assert_eq!(r.body["product_path"]["total"], 29);
    // The product steps of Gates 0–3 (1 + 4 + 6 + 6) join the company ones in «Не хватает:».
    let missing = r.body["missing"].as_array().unwrap();
    assert_eq!(missing.iter().filter(|m| m["product"] == true).count(), 17);
    let message = missing
        .iter()
        .find(|m| m["product"] == true && m["key"] == "product-message")
        .unwrap();
    assert_eq!(message["note"], "needs_decision");
    // Reading the navigator does not choose the product anywhere.
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/product-selection"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["product_id"], Value::Null);

    let r = call(
        &app,
        "GET",
        &format!("{uri}?product_id=0190a000-0000-7000-8000-000000000000"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let stranger = register(&app, "navigator-stranger@example.com").await;
    let r = call(&app, "GET", &uri, Some(&stranger), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(
        call(&app, "GET", &uri, None, None, None).await.status,
        StatusCode::UNAUTHORIZED
    );
}

/// #55: a confirmed РСЯ period budget is separate from the Search history and from weekly guidance.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_rsya_plan_versions(pool: PgPool) {
    let app = yandex_app(pool.clone(), "http://127.0.0.1:1");
    let (cookie, project) =
        yandex_project(&app, "rsya-plan@example.com", "https://shop.example/").await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": "Подарки"})),
        None,
    )
    .await;
    let category = &r.body["id"];
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(json!({"name": "Коза", "continuum": "pure_product", "primary_category_id": category})),
        None,
    )
    .await;
    let product = r.body["id"].as_str().unwrap();
    let (project_id, product_id) = (project.parse().unwrap(), product.parse().unwrap());
    let implementation = format!("{base}/products/{product}/implementation");
    let rsya = format!("{implementation}/rsya");
    let versions = format!("{rsya}/plan-versions");
    let tools = format!("{implementation}/paid-tools");
    let read_viz = |week: chrono::NaiveDate| {
        let app = &app;
        let url = format!("{implementation}/plan/visualization?week={week}");
        async move {
            let r = call(app, "GET", &url, c, None, None).await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
            r.body["product_paid"].clone()
        }
    };
    let start = chrono::Utc::now().date_naive() + chrono::Days::new(2);
    let end = start + chrono::Days::new(9);
    let period = json!({"start": start, "end": end});
    let input = |revision: &Value, budget: &str, expected_latest: &Value| json!({"revision": revision, "period": period, "budget": budget, "expected_latest": expected_latest});

    let empty = read_viz(start).await;
    for (index, tool) in ["yandex_search", "yandex_rsya"].into_iter().enumerate() {
        let placement = &empty["placements"][index];
        assert_eq!(placement["tool"], tool);
        assert_eq!(placement["approved"], Value::Null);
        assert_eq!(placement["launch_ready"], false);
        assert_eq!(placement["has_fact"], false);
    }

    let r = call(&app, "GET", &tools, c, None, None).await;
    assert_eq!(
        r.body["rsya"]["plan"]["missing"],
        json!(["landing", "groups", "counter", "goal"])
    );
    let r = call(
        &app,
        "POST",
        &versions,
        c,
        Some(input(
            &r.body["rsya"]["plan"]["revision"],
            "4800",
            &Value::Null,
        )),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/marketing-system"),
        c,
        Some(
            json!({"platform": {"products": {product: "https://shop.example/simvol-2027-koza"}},
            "infra": [], "channels": []}),
        ),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "POST",
        &format!("{rsya}/groups"),
        c,
        Some(json!({"jtbd": ""})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let group = r.body["rsya"]["groups"][0]["id"].clone();
    sqlx::query(
        "insert into oauth_accounts
         (id, project_id, source, client_id, account_id, scopes, access_token, refresh_token, expires_at,
          resource_id, resource_target, access)
         values ($1, $2, 'metrika', 'test-client', 'test-account', 'metrika:read', '', '',
                 now() + interval '1 hour', '105213127', 'https://shop.example/', 'available')",
    ).bind(uuid::Uuid::new_v4()).bind(project_id).execute(&pool).await.unwrap();
    guru_db::product_yandex::save_goal(
        &pool,
        project_id,
        product_id,
        Some(&guru_db::product_yandex::Goal {
            counter: "105213127".to_owned(),
            id: "485607064".to_owned(),
            name: "Покупка".to_owned(),
        }),
    )
    .await
    .unwrap();

    let update_field = |field: &str, value: &str| {
        let app = &app;
        let url = format!("{rsya}/field");
        let body = json!({"field": field, "value": value});
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    let r = update_field("expected_cpa", "175").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["rsya"]["launch"]["panel"]["budget"], 3500.0);
    let revision = &r.body["rsya"]["plan"]["revision"];
    let master = r.body["master"].clone();
    let search = r.body["search"]["plan"].clone();
    let rejected = call(
        &app,
        "POST",
        &versions,
        c,
        Some(input(revision, "4800.009", &Value::Null)),
        None,
    )
    .await;
    assert_eq!(rejected.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "POST",
        &versions,
        c,
        Some(input(revision, "4800", &Value::Null)),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let first = &r.body["rsya"]["plan"]["approved"];
    let snapshot = &first["snapshot"];
    assert_eq!(snapshot["period"], period);
    assert_eq!(snapshot["budget"], "4800");
    assert_eq!(snapshot["currency"], "RUB");
    assert_eq!(snapshot["placement"], "yandex_rsya");
    assert_eq!(
        snapshot["landing_url"],
        "https://shop.example/simvol-2027-koza"
    );
    assert_eq!(snapshot["groups"][0]["id"], group);
    assert_eq!(snapshot["goal"]["counter_id"], "105213127");
    assert_eq!(snapshot["goal"]["id"], "485607064");
    assert!(snapshot.get("comparison").is_none());
    assert_eq!(snapshot.get("clicks"), Some(&Value::Null));
    assert_eq!(snapshot.get("conversions"), Some(&Value::Null));
    assert_eq!(r.body["search"]["plan"], search);
    assert_eq!(r.body["master"], master);
    let retry = call(
        &app,
        "POST",
        &versions,
        c,
        Some(input(revision, "4800,00", &Value::Null)),
        None,
    )
    .await;
    assert_eq!(retry.body["rsya"]["plan"]["approved"], *first);

    let forecast = format!("{base}/forecast/products/{product}");
    let get_forecast = || call(&app, "GET", &forecast, c, None, None);
    let r = get_forecast().await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["plan_context"]["period_source"], "approved_plan");
    assert_eq!(r.body["plan_context"]["active_plan_version"], first["id"]);
    assert_eq!(r.body["timing"]["after"], period);
    assert_eq!(r.body["timing"]["before"], Value::Null);
    assert_eq!(r.body["inputs"]["budget"], "4800");

    let r = update_field("geography", "Тбилиси").await;
    assert_eq!(r.body["rsya"]["plan"]["approved"], *first);
    let stale = call(
        &app,
        "POST",
        &versions,
        c,
        Some(input(revision, "4900", &first["id"])),
        None,
    )
    .await;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    let r = call(
        &app,
        "POST",
        &versions,
        c,
        Some({
            let mut input = input(&r.body["rsya"]["plan"]["revision"], "4800", &first["id"]);
            input["comparison_confirmed"] = json!(true);
            input
        }),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let current = &r.body["rsya"]["plan"]["approved"];
    assert_ne!(current["id"], first["id"]);
    let comparison = &current["snapshot"]["comparison"];
    assert_eq!(comparison["time_zone"], "Europe/Moscow");
    assert_eq!(comparison["vat_mode"], "без НДС");
    assert_eq!(
        comparison["coverage"],
        "API Директа, все кампании кабинета, Тип площадки = Сети"
    );
    let r = get_forecast().await;
    assert_eq!(r.body["plan_context"]["period_source"], "none");
    assert_eq!(r.body["plan_context"]["plans"].as_array().unwrap().len(), 2);
    assert_eq!(r.body["plan_context"]["active_plan_version"], Value::Null);
    let set = |key: &str, value: &str| {
        let url = format!("{forecast}/period");
        let body = json!({"key": key, "value": value});
        let app = &app;
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    assert_eq!(
        set("plan", "10000000-0000-4000-8000-000000000001")
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let r = set("plan", current["id"].as_str().unwrap()).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = get_forecast().await;
    assert_eq!(r.body["plan_context"]["active_plan_version"], current["id"]);
    assert_eq!(r.body["timing"]["after"], period);
    assert_eq!(set("duration", "7").await.status, StatusCode::OK);
    let r = set("change", &end.to_string()).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = get_forecast().await;
    assert_eq!(r.body["plan_context"]["period_source"], "manual");
    assert_eq!(r.body["plan_context"]["plan_period_matches"], false);
    assert_eq!(
        r.body["timing"]["after"]["start"],
        json!(end.succ_opt().unwrap())
    );
    assert_eq!(r.body["inputs"]["budget"], Value::Null);

    let id = first["id"].as_str().unwrap();
    let r = call(&app, "GET", &format!("{versions}/{id}"), c, None, None).await;
    assert_eq!(r.body, *first);
    let r = call(
        &app,
        "GET",
        &format!("{implementation}/search/plan-versions/{id}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let count: i64 =
        sqlx::query_scalar("select count(*) from product_paid_plan_versions where product_id = $1")
            .bind(product_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 2);

    use chrono::Datelike;
    let monday = start - chrono::Days::new(u64::from(start.weekday().num_days_from_monday()));
    let sunday = monday + chrono::Days::new(6);
    let visualized = read_viz(start).await;
    let placements = &visualized["placements"];
    assert_eq!(placements[0]["approved"], Value::Null);
    let approved = &placements[1]["approved"];
    assert_eq!(approved["amount"], "4800");
    assert_eq!(approved["vat_mode"], "без НДС");
    assert_eq!(approved["period"], period);
    assert_eq!(approved["overlap"], json!({"start": start, "end": sunday}));
    assert_eq!(placements[1]["launch_ready"], false);
    assert_eq!(placements[1]["has_fact"], false);
    assert_ne!(visualized["connection"], "connected");
    assert_eq!(read_viz(start).await, visualized);
    let outside = read_viz(end + chrono::Days::new(7)).await;
    assert_eq!(outside["placements"][1]["approved"]["amount"], "4800");
    assert_eq!(outside["placements"][1]["approved"]["overlap"], Value::Null);

    let evaluation = format!("{base}/evaluation");
    let mut sheets = eval_direct_search("3000");
    let rows = sheets[0]["rows"].as_array_mut().unwrap();
    rows[0][0] = json!("Отчёт: API Директа · РСЯ · Эффективность");
    rows[2][0] = json!(format!("Период: {start} - {end}"));
    rows[7][0] = json!(format!(
        "Фильтры отчёта: {}",
        comparison["coverage"].as_str().unwrap()
    ));
    rows[9][4] = json!("РСЯ");
    rows[10][2] = json!("551");
    rows[10][4] = json!("РСЯ");
    rows[10][8] = json!("840");
    rows.pop();
    let entry = json!({"tool":"yandex_rsya","product_id":null});
    let preview = eval_post(
        &app,
        &cookie,
        &format!("{evaluation}/imports/preview"),
        json!({"file_name":"rsya.xlsx","sheets":sheets,"entry":entry}),
    )
    .await;
    let mut meta = preview.body["report"]["meta"].clone();
    assert!(meta.is_object(), "{:?}", preview.body);
    meta["confirmed"] = json!(true);
    let imported = eval_post(
        &app,
        &cookie,
        &format!("{evaluation}/imports"),
        json!({"file_name":"rsya.xlsx","sheets":sheets,"entry":entry,"meta":meta,"mode":"skip"}),
    )
    .await;
    assert_eq!(
        imported.body["outcome"]["kind"], "imported",
        "{:?}",
        imported.body
    );
    let view = call(&app, "GET", &format!("{evaluation}/data"), c, None, None).await;
    let campaign = view.body["registry"][0]["id"].as_str().unwrap();
    let landing = call(
        &app,
        "PUT",
        &format!("{evaluation}/registry/{campaign}/landings?placement=yandex_rsya"),
        c,
        Some(
            json!({"level":"group","entity_id":"551","page_key":format!("product:{product}"),
                    "checked_url":"https://shop.example/simvol-2027-koza","same_destination":true}),
        ),
        None,
    )
    .await;
    assert_eq!(landing.status, StatusCode::OK, "{:?}", landing.body);

    let link = |version: &Value, remove: bool| {
        let app = &app;
        let url = format!("{evaluation}/plan-links");
        let body = json!({"campaign_id":campaign,"tool":"yandex_rsya",
            "approved_version_id":version["id"],"remove_approved":remove});
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    let read = || {
        let app = &app;
        let url = format!("{evaluation}/approved-comparisons?placement=yandex_rsya");
        async move {
            let comparison = call(app, "GET", &url, c, None, None).await;
            assert_eq!(comparison.status, StatusCode::OK, "{:?}", comparison.body);
            comparison.body[0]["metrics"]
                .as_array()
                .unwrap()
                .iter()
                .find(|metric| metric["metric"] == "spend")
                .unwrap()
                .clone()
        }
    };
    assert_eq!(link(first, false).await.status, StatusCode::NO_CONTENT);
    let legacy = read().await;
    assert_eq!(legacy["plan"], "4800");
    assert_eq!(legacy["fact"], "3840");
    assert_eq!(legacy["reason"], "plan_comparison_missing");
    assert_eq!(legacy["absolute"], Value::Null);
    assert_eq!(link(first, true).await.status, StatusCode::NO_CONTENT);
    assert_eq!(link(current, false).await.status, StatusCode::NO_CONTENT);
    let spend = read().await;
    assert_eq!(spend["plan"], "4800");
    assert_eq!(spend["fact"], "3840");
    assert_eq!(spend["absolute"], "-960");
    assert_eq!(
        spend["relative"]
            .as_str()
            .unwrap()
            .parse::<rust_decimal::Decimal>()
            .unwrap(),
        "-0.2".parse::<rust_decimal::Decimal>().unwrap()
    );
    assert_eq!(spend["reason"], Value::Null);
    assert_eq!(read().await, spend);

    // A file import is not evidence that Direct's API returned data. Mark the same report as API-originated in
    // this fixture to exercise the stored Direct report and its product landing attribution without a live call.
    assert_eq!(read_viz(start).await["placements"][1]["has_fact"], false);
    sqlx::query("update evaluation_imports set source = 'api' where project_id = $1 and report_type = 'perf'")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();
    let with_report = read_viz(start).await;
    assert_eq!(with_report["placements"][0]["has_fact"], false);
    assert_eq!(with_report["placements"][1]["has_fact"], true);
    assert_eq!(with_report["placements"][1]["approved"], *approved);
    assert_eq!(
        read_viz(end + chrono::Days::new(7)).await["placements"][1]["has_fact"],
        false
    );

    let r = call(
        &app,
        "PUT",
        &format!("{base}/marketing-system"),
        c,
        Some(json!({
            "platform": {"products": {product: "https://shop.example/simvol-2027-koza"}},
            "infra": [],
            "channels": [{"key":"direct-rsya","status":"not_needed"}]
        })),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let disabled = read_viz(start).await;
    assert_eq!(disabled["placements"][0]["disabled"], false);
    assert_eq!(disabled["placements"][1]["disabled"], true);
    assert_eq!(disabled["placements"][1]["launch_ready"], false);
    assert_eq!(disabled["placements"][1]["approved"], *approved);

    // Launch, the period plan and a conversion count all use the same product goal.
    let today = guru_domain::passport_metrics::control_day(chrono::Utc::now());
    let from = (today - chrono::Days::new(7)).to_string();
    let to = (today - chrono::Days::new(1)).to_string();
    for (field, value) in [
        ("volume_from", from.as_str()),
        ("volume_to", to.as_str()),
        ("volume_evidence", "https://metrika.yandex.ru/"),
    ] {
        let r = update_field(field, value).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        assert_eq!(r.body["rsya"]["launch"]["volume"]["complete"], false);
    }
    let r = update_field("volume_count", "30").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let launch = &r.body["rsya"]["launch"];
    let goal = &r.body["rsya"]["plan"]["source"]["goal"];
    assert_eq!(goal["id"], "485607064");
    assert_eq!(goal["name"], "Покупка");
    assert_eq!(launch["goal"], goal["id"]);
    assert_eq!(launch["counter"], goal["counter_id"]);
    assert_eq!(launch["volume_check"]["goal_id"], goal["id"]);
    assert_eq!(launch["volume_check"]["counter_id"], goal["counter_id"]);
    assert_eq!(launch["volume"]["complete"], true);

    for (counter, id, launch_goal, mismatch) in [
        ("105213127", "485607065", "485607065", false),
        ("105213128", "485607064", "", true),
    ] {
        guru_db::product_yandex::save_goal(
            &pool,
            project_id,
            product_id,
            Some(&guru_db::product_yandex::Goal {
                counter: counter.to_owned(),
                id: id.to_owned(),
                name: "Другая цель".to_owned(),
            }),
        )
        .await
        .unwrap();
        let r = call(&app, "GET", &tools, c, None, None).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        let launch = &r.body["rsya"]["launch"];
        assert_eq!(launch["goal"], launch_goal);
        assert_eq!(launch["goal_counter_mismatch"], mismatch);
        assert_eq!(launch["volume"]["complete"], false);
        assert_eq!(launch["volume_check"]["goal_id"], "485607064");
        assert_eq!(launch["volume_check"]["counter_id"], "105213127");
    }
    sqlx::query("update oauth_accounts set resource_id = '105213128' where project_id = $1 and source = 'metrika'")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();
    let r = call(&app, "GET", &tools, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let launch = &r.body["rsya"]["launch"];
    assert_eq!(launch["counter"], "105213128");
    assert_eq!(launch["goal"], "485607064");
    assert_eq!(launch["volume"]["complete"], false);
}

/// docs/domain/02-gates-3-5.md «Яндекс Директ / РСЯ · Продукт/Услуга» and «Яндекс Директ / Мастер кампаний ·
/// Продукт/Услуга»: groups per JTBD, ads, fixation, duplicate, launch values, placements and the campaign card.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_rsya_master(pool: PgPool) {
    let db = pool.clone();
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{base}/categories"),
        c,
        Some(json!({"name": "Пицца"})),
        None,
    )
    .await;
    let pizza = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(
            json!({"name": "Маргарита", "continuum": "pure_product", "primary_category_id": pizza}),
        ),
        None,
    )
    .await;
    let p = r.body["id"].as_str().unwrap().to_owned();
    let tools = format!("{base}/products/{p}/implementation/paid-tools");
    let rsya = format!("{base}/products/{p}/implementation/rsya");
    let master = format!("{base}/products/{p}/implementation/master");

    // Nothing yet: «Не начато», no groups, the starter placements.
    let r = call(&app, "GET", &tools, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let s = &r.body["rsya"];
    assert_eq!(s["status"], "not_started");
    assert_eq!(s["groups"], json!([]));
    assert_eq!(
        s["launch"]["starter_placements"].as_array().unwrap().len(),
        54
    );
    assert_eq!(s["launch"]["count"]["ready"], 0);
    assert_eq!(s["launch"]["monday"], true);
    assert_eq!(r.body["master"]["status"], "not_started");
    assert_eq!(r.body["master"]["targeting"].as_array().unwrap().len(), 9);

    // A product without JTBD: opening the card creates the first group with no JTBD; only the first one.
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(
            json!({"name": "Пепперони", "continuum": "pure_product", "primary_category_id": pizza}),
        ),
        None,
    )
    .await;
    let other = format!(
        "{base}/products/{}/implementation/rsya/groups",
        r.body["id"].as_str().unwrap()
    );
    let r = call(&app, "POST", &other, c, Some(json!({"jtbd": ""})), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["rsya"]["groups"][0]["jtbd"], "");
    assert_eq!(
        r.body["rsya"]["groups"][0]["ads"].as_array().unwrap().len(),
        1
    );
    let r = call(&app, "POST", &other, c, Some(json!({"jtbd": ""})), None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Two JTBD: the main one and an additional one.
    for situation in ["вечером", "днём"] {
        let r = call(
            &app,
            "POST",
            &format!("{base}/products/{p}/jtbd"),
            c,
            None,
            None,
        )
        .await;
        let id = r.body["id"].as_str().unwrap().to_owned();
        call(
            &app,
            "PATCH",
            &format!("{base}/jtbd/{id}"),
            c,
            Some(json!({"situation": situation, "desired_action": "поужинать", "result": "не готовить"})),
            Some("1"),
        )
        .await;
    }
    let r = call(&app, "GET", &tools, c, None, None).await;
    let available = r.body["rsya"]["available_jtbd"].as_array().unwrap().clone();
    assert_eq!(available.len(), 2, "{available:?}");
    assert_eq!(available[0]["key"], "primary");

    let demand = format!("{base}/products/{p}/demand");
    let suggestion = "маргарита с доставкой";
    let imported = call(
        &app,
        "POST",
        &format!("{demand}/import"),
        c,
        Some(json!({"file_name":"direct.csv", "filter":"all", "rows":[
            ["Фраза", "Показы в месяц", "Переходы в мес", "Бюджет"],
            [suggestion, "1000", "50", "1000"]
        ]})),
        None,
    )
    .await;
    assert_eq!(imported.status, StatusCode::OK, "{:?}", imported.body);
    let assigned = call(
        &app,
        "PUT",
        &format!("{demand}/assignment"),
        c,
        Some(json!({"key":suggestion,"bucket":"primary"})),
        None,
    )
    .await;
    assert_eq!(assigned.status, StatusCode::OK, "{:?}", assigned.body);

    // A group starts as a separate draft with an empty ad.
    let r = call(
        &app,
        "POST",
        &format!("{rsya}/groups"),
        c,
        Some(json!({"jtbd": "primary"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let g = &r.body["rsya"]["groups"][0];
    let group = g["id"].as_str().unwrap().to_owned();
    let ad = g["ads"][0]["ad"]["id"].as_str().unwrap().to_owned();
    assert_eq!(g["number"], 1);
    assert_eq!(g["default_keywords"], json!([suggestion]));
    assert_eq!(g["readiness"]["ready"], false);
    assert_eq!(g["can_delete"], false);
    assert_eq!(
        r.body["rsya"]["available_jtbd"].as_array().unwrap().len(),
        2
    );
    let invalid = call(
        &app,
        "POST",
        &format!("{rsya}/groups"),
        c,
        Some(json!({"jtbd":"nope"})),
        None,
    )
    .await;
    assert_eq!(invalid.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Older groups have no audience JSON. Keep their saved conditions, and never select a suggestion for them.
    sqlx::query("update product_rsya_groups set audience = null where id = $1")
        .bind(group.parse::<uuid::Uuid>().unwrap())
        .execute(&db)
        .await
        .unwrap();
    let legacy = call(&app, "GET", &tools, c, None, None).await;
    assert_eq!(legacy.status, StatusCode::OK, "{:?}", legacy.body);
    assert_eq!(
        legacy.body["rsya"]["groups"][0]["default_keywords"],
        json!([suggestion])
    );
    assert_eq!(legacy.body["rsya"]["groups"][0]["phrase_count"], 0);
    assert_eq!(legacy.body["rsya"]["launch"]["groups"][0]["keywords"], "");

    // Not ready: fixation refused.
    let gu = format!("{rsya}/groups/{group}");
    let r = call(
        &app,
        "PUT",
        &format!("{gu}/fixed"),
        c,
        Some(json!({"fixed": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Keywords, a heading, a text and an image make the group ready.
    let image = json!({"id": "", "url": "https://cdn.example.com/a.png", "name": "a.png", "mime": "image/png",
        "size": 2048, "width": 1080, "height": 607, "link": true});
    for e in [
        json!({"op": "keywords", "value": "пицца на ужин"}),
        json!({"op": "item", "ad": ad, "list": "headings", "index": 0, "value": "Пицца к ужину"}),
        json!({"op": "item", "ad": ad, "list": "texts", "index": 0, "value": "Горячая за 30 минут"}),
        json!({"op": "image_add", "ad": ad, "image": image}),
        json!({"op": "cta", "ad": ad, "value": "go_to_site"}),
        json!({"op": "sitelink", "ad": ad, "index": 0, "field": "title", "value": "Меню"}),
    ] {
        let r = call(&app, "PUT", &gu, c, Some(e), None).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let long = json!({"op": "item", "ad": ad, "list": "headings", "index": 0, "value": "x".repeat(10_001)});
    let r = call(&app, "PUT", &gu, c, Some(long), None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let bad = json!({"op": "image_add", "ad": ad, "image": {"id": "", "url": "javascript:alert(1)", "name": "x"}});
    let r = call(&app, "PUT", &gu, c, Some(bad), None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(&app, "GET", &tools, c, None, None).await;
    let g = &r.body["rsya"]["groups"][0];
    assert_eq!(g["readiness"]["ready"], true, "{g:?}");
    assert_eq!(g["status"], "ready");
    assert_eq!(g["phrase_count"], 1);
    assert_eq!(g["ads"][0]["images"][0]["family"], "wide");
    assert_eq!(g["ads"][0]["ad"]["cta"], "go_to_site");
    assert_eq!(r.body["rsya"]["status"], "in_progress");
    assert_eq!(r.body["rsya"]["ad_count"], 1);

    // «Зафиксировать группу»; a fixed group refuses edits.
    let r = call(
        &app,
        "PUT",
        &format!("{gu}/fixed"),
        c,
        Some(json!({"fixed": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["rsya"]["groups"][0]["fixed"], true);
    let r = call(
        &app,
        "PUT",
        &gu,
        c,
        Some(json!({"op": "name", "value": "Ужин"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // An editing copy keeps the ad independent and does not inherit audience conditions.
    let dup = format!("{gu}/duplicate");
    let r = call(&app, "POST", &dup, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let groups = r.body["rsya"]["groups"].as_array().unwrap().clone();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[1]["fixed"], false);
    assert_eq!(groups[1]["keywords"], "");
    assert_ne!(
        groups[1]["ads"][0]["ad"]["id"],
        groups[0]["ads"][0]["ad"]["id"]
    );
    assert_eq!(r.body["rsya"]["available_jtbd"], json!(available));
    assert_eq!(
        r.body["rsya"]["launch"]["groups"].as_array().unwrap().len(),
        2
    );
    let same_jtbd = call(
        &app,
        "POST",
        &format!("{rsya}/groups"),
        c,
        Some(json!({"jtbd":"primary"})),
        None,
    )
    .await;
    assert_eq!(same_jtbd.status, StatusCode::OK, "{:?}", same_jtbd.body);
    let same_group = same_jtbd.body["rsya"]["groups"][2]["id"].as_str().unwrap();
    let same_url = format!("{rsya}/groups/{same_group}");
    let no_phrases = json!({
        "op":"audience","value":{
            "keywords":"","segment":"Сегмент РСЯ",
            "include":"Посмотрел карточку", "exclude":"Оформил заказ",
            "domains":"one.example\ntwo.example\nthree.example", "autotargeting":false
        }
    });
    let updated = call(&app, "PUT", &same_url, c, Some(no_phrases.clone()), None).await;
    assert_eq!(updated.status, StatusCode::OK, "{:?}", updated.body);
    let reopened = call(&app, "GET", &tools, c, None, None).await;
    let group_views = &reopened.body["rsya"]["groups"];
    assert_eq!(group_views[0]["id"], group);
    assert_eq!(group_views[0]["audience"]["keywords"], "пицца на ужин");
    assert_eq!(group_views[0]["ads"][0]["ad"]["id"], ad);
    assert_eq!(group_views[2]["jtbd_key"], group_views[0]["jtbd_key"]);
    assert_eq!(group_views[2]["audience"], no_phrases["value"]);
    let launch = &reopened.body["rsya"]["launch"]["groups"][2];
    assert_eq!(launch["id"], same_group);
    assert_eq!(launch["keywords"], "");
    assert_eq!(launch["audience"], no_phrases["value"]);
    let removed = call(&app, "DELETE", &same_url, c, None, None).await;
    assert_eq!(removed.status, StatusCode::OK, "{:?}", removed.body);
    // A fixed group is not deleted; the copy is.
    let r = call(&app, "DELETE", &gu, c, None, None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let copy = groups[1]["id"].as_str().unwrap();
    let r = call(
        &app,
        "DELETE",
        &format!("{rsya}/groups/{copy}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["rsya"]["groups"].as_array().unwrap().len(), 1);
    // «Вернуть в редактирование».
    let r = call(
        &app,
        "PUT",
        &format!("{gu}/fixed"),
        c,
        Some(json!({"fixed": false})),
        None,
    )
    .await;
    assert_eq!(r.body["rsya"]["groups"][0]["fixed"], false);

    // Launch values, the volume check stamp, checks and own placements.
    for (field, value) in [
        ("geography", "Москва"),
        ("launch_date", "2027-01-05"),
        ("promotion_type", "скидка"),
        ("expected_cpa", "500"),
        ("volume_count", "12"),
    ] {
        let r = call(
            &app,
            "PUT",
            &format!("{rsya}/field"),
            c,
            Some(json!({"field": field, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{field}: {:?}", r.body);
    }
    let r = call(
        &app,
        "PUT",
        &format!("{rsya}/field"),
        c,
        Some(json!({"field": "promotion_type", "value": "лотерея"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let checks = format!("{rsya}/checks");
    let r = call(
        &app,
        "PUT",
        &checks,
        c,
        Some(json!({"key": "nope", "checked": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &checks,
        c,
        Some(json!({"key": "balance_ready", "checked": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let l = &r.body["rsya"]["launch"];
    assert_eq!(l["geography"], "Москва");
    assert_eq!(l["launch_date"], "2027-01-05");
    assert_eq!(l["monday"], false);
    assert_eq!(l["promotion"]["kind"], "скидка");
    assert_eq!(l["expected_cpa"], "500");
    assert_eq!(l["volume_check"]["count"], "12");
    assert!(l["volume_check"]["checked_at"].is_string());
    assert_eq!(l["checks"], json!(["balance_ready"]));
    let r = call(&app, "POST", &format!("{rsya}/placements"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let placement = r.body["rsya"]["launch"]["placements"][0]["placement"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let pu = format!("{rsya}/placements/{placement}");
    let r = call(
        &app,
        "PUT",
        &pu,
        c,
        Some(json!({"field": "placement", "value": "games.example.com"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let l = &r.body["rsya"]["launch"];
    assert_eq!(
        l["placements"][0]["placement"]["placement"],
        "games.example.com"
    );
    assert!(
        l["exclusions_copy"]
            .as_str()
            .unwrap()
            .contains("games.example.com")
    );
    let r = call(&app, "DELETE", &pu, c, None, None).await;
    assert_eq!(r.body["rsya"]["launch"]["placements"], json!([]));
    let r = call(&app, "DELETE", &pu, c, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Мастер кампаний: values, the selects, the status.
    let mf = format!("{master}/field");
    for (field, value) in [
        ("decision", "prepare"),
        ("launch_status", "ready"),
        ("campaign_name", "Мастер · Маргарита"),
        ("objective", "Заявки"),
        ("budget", "10 000"),
        ("utm", "utm_source=yandex"),
        ("creative", "баннер"),
        ("notes", "проверить пиксель"),
        ("geography", "Москва"),
        ("jtbd", "primary"),
    ] {
        let r = call(
            &app,
            "PUT",
            &mf,
            c,
            Some(json!({"field": field, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{field}: {:?}", r.body);
    }
    for (field, value) in [("decision", "maybe"), ("jtbd", "nope")] {
        let r = call(
            &app,
            "PUT",
            &mf,
            c,
            Some(json!({"field": field, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{field}");
    }
    let r = call(&app, "GET", &tools, c, None, None).await;
    let m = &r.body["master"];
    assert_eq!(m["decision"], "prepare");
    assert_eq!(m["campaign_name"], "Мастер · Маргарита");
    assert_eq!(m["targeting"][0]["value"], "Москва");
    assert_eq!(m["creative"], "баннер");
    assert_eq!(m["notes"], "проверить пиксель");
    // No landing in the Gate 0 platform → «В работе».
    assert_eq!(m["status"], "in_progress");
    assert_eq!(m["landing_url"], "");
    let seg = format!("{master}/segment");
    let nil = "00000000-0000-0000-0000-000000000000";
    let r = call(&app, "PUT", &seg, c, Some(json!({"segment_id": nil})), None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &seg,
        c,
        Some(json!({"segment_id": null})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["master"]["segment_id"], Value::Null);
    let r = call(
        &app,
        "PUT",
        &mf,
        c,
        Some(json!({"field": "decision", "value": "hold"})),
        None,
    )
    .await;
    assert_eq!(r.body["master"]["status"], "not_required");
    assert_eq!(r.body["master"]["label"], "not_launching");

    // Another account sees nothing.
    let other = register(&app, "other@example.com").await;
    let o = Some(other.as_str());
    let r = call(&app, "GET", &tools, o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "POST", &format!("{rsya}/placements"), o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

// ---------- Yandex data sources (docs/integrations/yandex.md) ----------

const YANDEX_KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_metrika_control_view_proves_only_the_current_test(pool: PgPool) {
    use guru_db::{metrika_company, oauth_accounts, users};
    use guru_integrations::secrets::{TokenCipher, aad};
    use uuid::Uuid;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let stub = MockServer::start().await;
    let app = yandex_app(pool.clone(), &stub.uri());
    let email = "metrika-control-view@example.com";
    let (cookie, project) = yandex_project(&app, email, "shop.example/catalog?set=1").await;
    let c = Some(cookie.as_str());
    let root = format!("/api/projects/{project}");
    let endpoint = format!("{root}/traffic-readiness/metrika/control-view");
    let project_id = Uuid::parse_str(&project).unwrap();
    let read = || call(&app, "GET", &endpoint, c, None, None);
    let act = |action| call(&app, "POST", &endpoint, c, Some(action), None);
    assert_eq!(read().await.body["status"], "counter_missing");

    let mut fields = metrika_company::Values {
        counter_id: Some("105213127".to_owned()),
        ..Default::default()
    };
    metrika_company::save(&pool, project_id, &fields)
        .await
        .unwrap();
    assert_eq!(read().await.body["status"], "access_missing");
    let user = users::find_by_email(&pool, email)
        .await
        .unwrap()
        .unwrap()
        .id;
    let grant = Uuid::new_v4();
    let cipher = TokenCipher::from_base64(YANDEX_KEY).unwrap();
    oauth_accounts::replace(
        &pool,
        &oauth_accounts::NewGrant {
            id: grant,
            project_id,
            source: "metrika",
            connected_by: user,
            client_id: "test-client",
            account_id: "555",
            login: "",
            role: "",
            representative: "",
            scopes: "metrika:read",
            access_token: &cipher.seal("metrika-token", &aad(grant.as_bytes(), "access")),
            refresh_token: &cipher.seal("metrika-refresh", &aad(grant.as_bytes(), "refresh")),
            expires_at: chrono::Utc::now() + chrono::Duration::hours(1),
        },
    )
    .await
    .unwrap();
    oauth_accounts::bind_resource(
        &pool,
        grant,
        &oauth_accounts::Binding {
            resource_id: "105213127",
            target: "https://shop.example/",
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(read().await.body["status"], "idle");

    let first = act(json!({"action":"start"})).await;
    assert_eq!(first.status, StatusCode::OK, "{:?}", first.body);
    assert_eq!(first.body["status"], "waiting");
    let current = act(json!({"action":"start"})).await;
    let test_id = &current.body["test_id"];
    let url = current.body["test_url"].as_str().unwrap();
    assert!(
        url.starts_with("https://shop.example/catalog?set=1&guru_control_view="),
        "{url}"
    );
    assert_ne!(first.body["test_id"], *test_id);
    assert_eq!(
        act(json!({"action":"check","test_id":first.body["test_id"]}))
            .await
            .status,
        StatusCode::CONFLICT
    );
    assert!(stub.received_requests().await.unwrap().is_empty());

    let report = |data: Value, lag, sampled| {
        Mock::given(method("GET"))
            .and(path("/stat/v1/data"))
            .and(header("Authorization", "OAuth metrika-token"))
            .and(query_param("ids", "105213127"))
            .and(query_param("metrics", "ym:pv:pageviews"))
            .and(query_param("dimensions", "ym:pv:URL,ym:pv:dateTime"))
            .and(query_param("filters", format!("ym:pv:URL=='{url}'")))
            .and(query_param("accuracy", "full"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "query":{"ids":[105213127]}, "sampled":sampled, "data":data, "data_lag":lag
            })))
            .expect(1)
    };
    let check = || act(json!({"action":"check", "test_id":test_id}));
    for (data, lag, sampled, status) in [
        (json!([]), 30, false, "waiting"),
        (json!([]), 0, false, "missing"),
        (
            json!([{"dimensions":[{"name":"https://shop.example/catalog?set=1"},
            {"name":"2026-12-13 12:00:00"}],"metrics":[20]}]),
            0,
            false,
            "unavailable",
        ),
        (
            json!([{"dimensions":[{"name":url},{"name":"2026-12-13 12:34:56"}],"metrics":[1]}]),
            0,
            true,
            "unavailable",
        ),
        (
            json!([{"dimensions":[{"name":url},{"name":"2026-12-13 12:34:56"}],"metrics":[1]}]),
            0,
            false,
            "confirmed",
        ),
    ] {
        let report = report(data, lag, sampled).mount_as_scoped(&stub).await;
        let result = check().await;
        assert_eq!(result.status, StatusCode::OK, "{:?}", result.body);
        assert_eq!(result.body["status"], status, "{:?}", result.body);
        assert!(result.body["checked_at"].is_string());
        assert_eq!(
            result.body["hit_at"].as_str(),
            (status == "confirmed").then_some("2026-12-13T12:34:56")
        );
        drop(report);
    }
    let saved = read().await;
    assert_eq!(saved.body["status"], "confirmed");
    assert_eq!(saved.body["counter_id"], "105213127");
    assert_eq!(saved.body["test_url"], url);
    assert_eq!(check().await.body, saved.body);
    assert_eq!(stub.received_requests().await.unwrap().len(), 5);

    fields.counter_id = Some("105213128".to_owned());
    metrika_company::save(&pool, project_id, &fields)
        .await
        .unwrap();
    let different_counter = read().await;
    assert_eq!(different_counter.body["status"], "counter_mismatch");
    assert_eq!(different_counter.body["hit_at"], Value::Null);

    fields.counter_id = Some("105213127".to_owned());
    metrika_company::save(&pool, project_id, &fields)
        .await
        .unwrap();
    let profile = call(&app, "GET", &format!("{root}/profile"), c, None, None).await;
    let version = profile.body["version"].to_string();
    let changed = call(
        &app,
        "PUT",
        &format!("{root}/profile"),
        c,
        Some(json!({"website":"https://shop.example/another-page"})),
        Some(&version),
    )
    .await;
    assert_eq!(changed.status, StatusCode::OK, "{:?}", changed.body);
    assert_eq!(read().await.body["status"], "idle");
    assert_eq!(check().await.status, StatusCode::CONFLICT);
}

fn yandex_app(pool: PgPool, stub: &str) -> Router {
    yandex_app_with_origins(pool, stub, Vec::new())
}

fn yandex_app_with_origins(pool: PgPool, stub: &str, cors_origins: Vec<String>) -> Router {
    guru_http::router(yandex_state(pool, stub, cors_origins))
}

fn yandex_state(pool: PgPool, stub: &str, cors_origins: Vec<String>) -> guru_http::AppState {
    use guru_integrations::yandex::{Endpoints, OAuthApp, Yandex, YandexConfig};
    guru_http::AppState {
        pool,
        integrations: guru_http::Integrations {
            yandex: Yandex::new(YandexConfig {
                app: Some(OAuthApp {
                    client_id: "test-client".into(),
                    client_secret: "test-secret".into(),
                }),
                direct_app: None,
                redirect_uri: "https://api.test/api/integrations/yandex/callback".into(),
                cloud: None,
                endpoints: Endpoints::all_at(stub),
            }),
            token_cipher: Some(
                guru_integrations::secrets::TokenCipher::from_base64(YANDEX_KEY).unwrap(),
            ),
            web_origin: "https://web.test".into(),
        },
        config: guru_http::HttpConfig {
            allow_signup: true,
            cookie_secure: false,
            cors_origins,
        },
    }
}

async fn yandex_project(app: &Router, email: &str, website: &str) -> (String, String) {
    let cookie = register(app, email).await;
    let project = new_project(app, &cookie).await;
    let r = call(
        app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        Some(&cookie),
        Some(json!({"niche": "пицца", "website": website, "geography": "Москва"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    (cookie, project)
}

/// Starts «Подключить»: the authorize URL and the binding cookie (`name=value`).
async fn yandex_connect(
    app: &Router,
    cookie: &str,
    project: &str,
    source: &str,
) -> (String, String) {
    let r = call(
        app,
        "POST",
        &format!("/api/projects/{project}/yandex/{source}/connect"),
        Some(cookie),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    (
        r.body["url"].as_str().unwrap().to_owned(),
        r.cookie.expect("binding cookie"),
    )
}

/// The authorize URL query as pairs.
fn yandex_query(url: &str) -> std::collections::HashMap<String, String> {
    let (path, query) = url.split_once('?').unwrap();
    assert!(path.ends_with("/authorize"), "{path}");
    query
        .split('&')
        .map(|kv| {
            let (k, v) = kv.split_once('=').unwrap();
            let decode = |s: &str| {
                let mut out = Vec::new();
                let b = s.as_bytes();
                let mut i = 0;
                while i < b.len() {
                    if b[i] == b'%' {
                        out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
                        i += 3;
                    } else {
                        out.push(if b[i] == b'+' { b' ' } else { b[i] });
                        i += 1;
                    }
                }
                String::from_utf8(out).unwrap()
            };
            (decode(k), decode(v))
        })
        .collect()
}

/// The callback as the browser sends it: the status and `Location`.
async fn yandex_callback(app: &Router, query: &str, cookies: &[&str]) -> (StatusCode, String) {
    let req = Request::builder()
        .uri(format!("/api/integrations/yandex/callback?{query}"))
        .header(header::COOKIE, cookies.join("; "))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned())
        .unwrap_or_default();
    (res.status(), location)
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn yandex_oauth_returns_to_initiating_allowed_frontend(pool: PgPool) {
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let stub = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("grant_type=authorization_code"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "fixture-access", "refresh_token": "fixture-refresh", "expires_in": 3600,
            "token_type": "bearer", "scope": "metrika:read"
        })))
        .expect(2)
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path("/info"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"id": "4242", "login": "fixture-owner"})),
        )
        .expect(2)
        .mount(&stub)
        .await;

    let old = "https://old.web.test";
    let new = "https://new.web.test";
    let fallback = "https://web.test";
    let app = yandex_app_with_origins(
        pool.clone(),
        &stub.uri(),
        vec![old.into(), format!("{new}/")],
    );
    let (cookie, project) =
        yandex_project(&app, "oauth-origin@example.com", "https://pizza.ru/").await;
    let start = async |origin: Option<&str>| {
        let mut req = Request::builder()
            .method("POST")
            .uri(format!("/api/projects/{project}/yandex/metrika/connect"))
            .header(header::COOKIE, &cookie);
        if let Some(origin) = origin {
            req = req.header(header::ORIGIN, origin);
        }
        let res = app
            .clone()
            .oneshot(req.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let binding = res.headers()[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned();
        let body: Value =
            serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
        let state = yandex_query(body["url"].as_str().unwrap())["state"].clone();
        (state, binding)
    };
    // Open parallel attempts, then complete them in reverse order.
    let (old_state, old_binding) = start(Some(old)).await;
    let (new_state, new_binding) = start(Some(new)).await;
    for (state, binding, expected) in [(new_state, new_binding, new), (old_state, old_binding, old)]
    {
        let (status, location) = yandex_callback(
            &app,
            &format!("state={state}&code=good-code"),
            &[&cookie, &binding],
        )
        .await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(
            location,
            format!("{expected}/projects/{project}/passport?yandex=metrika&result=authorized")
        );
    }
    for (origin, expected) in [
        (Some(old), old),
        (Some(new), new),
        (Some("https://new.web.test.evil.test"), fallback),
        (Some("https://new.web.test/path"), fallback),
        (Some("null"), fallback),
        (None, fallback),
    ] {
        let (state, binding) = start(origin).await;
        let query = format!("state={state}&error=access_denied");
        let (status, location) = yandex_callback(&app, &query, &[&cookie, &binding]).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(
            location,
            format!(
                "{expected}/projects/{project}/passport?yandex=metrika&result=authorization_denied"
            )
        );
    }
    // An origin removed from the allowlist while the attempt is open uses the fallback.
    let (state, binding) = start(Some(new)).await;
    let changed = yandex_app_with_origins(pool, &stub.uri(), vec![old.into()]);
    let (status, location) = yandex_callback(
        &changed,
        &format!("state={state}&error=access_denied"),
        &[&cookie, &binding],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(
        location,
        format!(
            "{fallback}/projects/{project}/passport?yandex=metrika&result=authorization_denied"
        )
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn yandex_sources_not_configured(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "ya-off@example.com").await;
    let project = new_project(&app, &cookie).await;
    let uri = format!("/api/projects/{project}/yandex");
    let r = call(&app, "GET", &uri, Some(&cookie), None, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["target"], "");
    let states: Vec<_> = r.body["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["source"].as_str().unwrap(),
                s["state"].as_str().unwrap(),
                s["note"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        states,
        [
            ("webmaster", "not_configured", "no_site"),
            ("metrika", "not_configured", "no_site"),
            ("wordstat", "not_configured", "no_site"),
            ("direct", "not_configured", "no_site")
        ]
    );
    let c = call(
        &app,
        "POST",
        &format!("{uri}/metrika/connect"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(c.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(c.body["error"]["code"], "not_configured");
    let w = call(
        &app,
        "POST",
        &format!("{uri}/wordstat/connect"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(w.status, StatusCode::NOT_FOUND);
    let other = register(&app, "ya-off-other@example.com").await;
    let r = call(&app, "GET", &uri, Some(&other), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn metrika_account_choice_and_counter_binding_are_project_scoped(pool: PgPool) {
    use wiremock::matchers::{body_string_contains, header as h, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};
    let stub = MockServer::start().await;
    for (code, token, login, account) in [
        ("first-code", "first-token", "pizza-owner", "101"),
        ("second-code", "second-token", "cleaning-owner", "202"),
    ] {
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains(format!("code={code}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "access_token": token, "refresh_token": format!("{token}-refresh"),
                "expires_in": 3600, "token_type": "bearer", "scope": "metrika:read"
            })))
            .mount(&stub)
            .await;
        Mock::given(method("GET"))
            .and(path("/info"))
            .and(h("Authorization", format!("OAuth {token}")))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"id": account, "login": login})),
            )
            .mount(&stub)
            .await;
    }
    Mock::given(method("GET"))
        .and(path("/management/v1/counter/22222222"))
        .and(h("Authorization", "OAuth first-token"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "errors": [{"error_type": "access_denied"}]
        })))
        .mount(&stub)
        .await;
    for (token, id, site, goal, name) in [
        ("first-token", 11111111, "pizza.ru", 111, "Заказать пиццу"),
        (
            "second-token",
            22222222,
            "cleaning.ru",
            222,
            "Заказать уборку",
        ),
        (
            "second-token",
            33333333,
            "cleaning.ru",
            333,
            "Заказать химчистку",
        ),
        ("second-token", 44444444, "other.ru", 444, "Другой сайт"),
    ] {
        Mock::given(method("GET"))
            .and(path(format!("/management/v1/counter/{id}")))
            .and(h("Authorization", format!("OAuth {token}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "counter": {"id": id, "name": site, "site": site,
                "time_zone_name": "Europe/Moscow"}
            })))
            .mount(&stub)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/management/v1/counter/{id}/goals")))
            .and(h("Authorization", format!("OAuth {token}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "goals": [{"id": goal, "name": name, "type": "url"}]
            })))
            .mount(&stub)
            .await;
    }
    let app = yandex_app(pool, &stub.uri());
    let (cookie, first) =
        yandex_project(&app, "metrika-isolation@example.com", "https://pizza.ru/").await;
    let second = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let profile = call(
        &app,
        "PUT",
        &format!("/api/projects/{second}/profile"),
        c,
        Some(json!({"niche": "уборка", "website": "https://cleaning.ru/", "geography": "Москва"})),
        Some("0"),
    )
    .await;
    assert_eq!(profile.status, StatusCode::OK, "{:?}", profile.body);
    let set_counter = async |project: &str, counter: &str| {
        let r = call(
            &app,
            "PUT",
            &format!("/api/projects/{project}/traffic-readiness/metrika"),
            c,
            Some(json!({"counter_id": counter})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    };
    set_counter(&first, "11111111").await;
    set_counter(&second, "22222222").await;
    let authorize = async |project: &str, code: &str| {
        let (url, binding) = yandex_connect(&app, &cookie, project, "metrika").await;
        let query = yandex_query(&url);
        assert_eq!(query["force_confirm"], "yes");
        assert_eq!(query["scope"], "metrika:read");
        let (status, location) = yandex_callback(
            &app,
            &format!("state={}&code={code}", query["state"]),
            &[&cookie, &binding],
        )
        .await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert!(location.ends_with("result=authorized"), "{location}");
    };
    let check = async |project: &str| {
        let r = call(
            &app,
            "POST",
            &format!("/api/projects/{project}/yandex/metrika/check"),
            c,
            None,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        r.body
    };
    let sources = async |project: &str| {
        let r = call(
            &app,
            "GET",
            &format!("/api/projects/{project}/yandex"),
            c,
            None,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        r.body
    };
    let goals = async |project: &str| {
        call(
            &app,
            "GET",
            &format!("/api/projects/{project}/traffic-readiness/metrika/goals"),
            c,
            None,
            None,
        )
        .await
    };

    authorize(&first, "first-code").await;
    let first_bound = check(&first).await;
    assert_eq!(first_bound["state"], "connected");
    assert_eq!(first_bound["resource"]["id"], "11111111");
    assert_eq!(first_bound["metrika_read_scope"], true);
    let first_goals = goals(&first).await;
    assert_eq!(first_goals.status, StatusCode::OK);
    assert_eq!(first_goals.body["goals"][0]["id"], "111");
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{first}/traffic-readiness/metrika/primary-goal"),
        c,
        Some(json!({"goal_id": "111"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    // The browser initially authorized the first account for the second project.
    authorize(&second, "first-code").await;
    let denied = check(&second).await;
    assert_eq!(denied["state"], "authorized");
    assert_eq!(denied["account"]["login"], "pizza-owner");
    assert_eq!(denied["metrika_read_scope"], true);
    assert_eq!(denied["error"], "permission_missing");
    assert!(denied["resource"].is_null());
    let r = sources(&second).await;
    assert_eq!(r["counter"], "22222222");
    assert_eq!(r["target"], "https://cleaning.ru/");
    assert_eq!(goals(&second).await.status, StatusCode::CONFLICT);

    // A separate authorization selects the correct account and verifies only its own counter.
    authorize(&second, "second-code").await;
    let connected = check(&second).await;
    assert_eq!(connected["state"], "connected");
    assert_eq!(connected["account"]["login"], "cleaning-owner");
    assert_eq!(connected["resource"]["id"], "22222222");
    assert_eq!(connected["resource"]["site"], "https://cleaning.ru/");
    let r = goals(&second).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["counter"], "22222222");
    assert_eq!(r.body["goals"][0]["id"], "222");

    // Another counter for the same domain must be verified before exposing its goals.
    set_counter(&second, "33333333").await;
    let r = sources(&second).await;
    assert_eq!(r["sources"][1]["state"], "authorized");
    assert_eq!(r["sources"][1]["error"], "binding_mismatch");
    assert!(r["sources"][1]["resource"].is_null());
    assert_eq!(goals(&second).await.status, StatusCode::CONFLICT);
    assert_eq!(check(&second).await["resource"]["id"], "33333333");
    assert_eq!(goals(&second).await.body["goals"][0]["id"], "333");

    // A successful API response for a different domain cannot bind that counter.
    set_counter(&second, "44444444").await;
    let r = check(&second).await;
    assert_eq!(r["state"], "authorized");
    assert_eq!(r["error"], "resource_mismatch");
    assert!(r["resource"].is_null());
    assert_eq!(goals(&second).await.status, StatusCode::CONFLICT);
    let first_after = sources(&first).await;
    assert_eq!(first_after["sources"][1], first_bound);
    assert_eq!(goals(&first).await.body, first_goals.body);
    let first_tr = call(
        &app,
        "GET",
        &format!("/api/projects/{first}/traffic-readiness"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(first_tr.body["metrika"]["primary_goal"]["id"], "111");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn yandex_metrika_oauth_connect_discover_refresh_disconnect(pool: PgPool) {
    use wiremock::matchers::{body_string_contains, header as h, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};
    let stub = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("grant_type=authorization_code"))
        .and(body_string_contains("code=good-code"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "acc-token-1", "refresh_token": "ref-token-1", "expires_in": 3600,
            "token_type": "bearer", "scope": "metrika:read"})))
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("grant_type=refresh_token"))
        .and(body_string_contains("refresh_token=ref-token-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "acc-token-2", "refresh_token": "ref-token-2", "expires_in": 3600,
            "token_type": "bearer", "scope": "metrika:read"})))
        .expect(1)
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path("/info"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"id": "4242", "login": "pizza-owner"})),
        )
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path("/management/v1/counters"))
        .and(h("Authorization", "OAuth acc-token-1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"rows": 2, "counters": [
            {"id": 98765432, "name": "Пиццерия", "site": "pizza.ru", "owner_login": "pizza-owner"},
            {"id": 11, "name": "Другой", "site": "other.ru"}]})),
        )
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path("/management/v1/counters"))
        .and(h("Authorization", "OAuth acc-token-2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"rows": 1, "counters": [
            {"id": 98765432, "name": "Пиццерия", "site": "pizza.ru", "owner_login": "pizza-owner"}]})))
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/revoke_token"))
        .and(body_string_contains("access_token=acc-token-2"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&stub)
        .await;

    let app = yandex_app(pool.clone(), &stub.uri());
    let (cookie, project) =
        yandex_project(&app, "ya-metrika@example.com", "https://pizza.ru/menu").await;
    let sources = format!("/api/projects/{project}/yandex");
    let r = call(&app, "GET", &sources, Some(&cookie), None, None).await;
    assert_eq!(r.body["target"], "https://pizza.ru/");
    assert_eq!(r.body["sources"][1]["state"], "not_connected");
    assert_eq!(r.body["sources"][1]["note"], "needs_account");
    assert_eq!(
        r.body["sources"][2]["state"], "not_configured",
        "no Cloud key for Wordstat"
    );

    // The authorize URL: client, scope, redirect URI, state and PKCE S256.
    let (url, binding) = yandex_connect(&app, &cookie, &project, "metrika").await;
    let q = yandex_query(&url);
    assert_eq!(q["response_type"], "code");
    assert_eq!(q["client_id"], "test-client");
    assert_eq!(q["scope"], "metrika:read");
    assert_eq!(
        q["redirect_uri"],
        "https://api.test/api/integrations/yandex/callback"
    );
    assert_eq!(q["code_challenge_method"], "S256");
    assert_eq!(q["code_challenge"].len(), 43);
    assert!(q["state"].len() >= 40);
    assert!(!q.contains_key("client_secret"));
    assert!(binding.starts_with("guru_yandex_oauth_"));

    // Another browser (no binding cookie) cannot finish this attempt; the state is spent.
    let spent = format!("state={}&code=good-code", q["state"]);
    let (status, location) = yandex_callback(&app, &spent, &[&cookie]).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(
        location,
        format!("https://web.test/projects/{project}/passport?yandex=metrika&result=invalid_state")
    );
    let (status, _) = yandex_callback(&app, &spent, &[&cookie, &binding]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "a state is used once");

    // The user refused at Yandex.
    let (url, binding) = yandex_connect(&app, &cookie, &project, "metrika").await;
    let query = format!("state={}&error=access_denied", yandex_query(&url)["state"]);
    let (_, location) = yandex_callback(&app, &query, &[&cookie, &binding]).await;
    assert!(
        location.ends_with("result=authorization_denied"),
        "{location}"
    );

    // An expired attempt.
    let (url, binding) = yandex_connect(&app, &cookie, &project, "metrika").await;
    sqlx::query("update oauth_states set expires_at = now() - interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();
    let query = format!("state={}&code=good-code", yandex_query(&url)["state"]);
    let (_, location) = yandex_callback(&app, &query, &[&cookie, &binding]).await;
    assert!(
        location.ends_with("result=authorization_expired"),
        "{location}"
    );

    // The real flow: exchange, scope check, identity, sealed storage.
    let (url, binding) = yandex_connect(&app, &cookie, &project, "metrika").await;
    let query = format!("state={}&code=good-code", yandex_query(&url)["state"]);
    let (status, location) = yandex_callback(&app, &query, &[&cookie, &binding]).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(
        location,
        format!("https://web.test/projects/{project}/passport?yandex=metrika&result=authorized")
    );
    let (access, refresh): (Vec<u8>, Vec<u8>) = sqlx::query_as(
        "select access_token, refresh_token from oauth_accounts where source = 'metrika'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        !access.windows(11).any(|w| w == b"acc-token-1"),
        "tokens are sealed"
    );
    assert!(!refresh.windows(11).any(|w| w == b"ref-token-1"));
    let r = call(&app, "GET", &sources, Some(&cookie), None, None).await;
    let m = &r.body["sources"][1];
    assert_eq!(m["state"], "authorized");
    assert_eq!(m["account"]["login"], "pizza-owner");
    assert_eq!(m["note"], "not_checked");
    assert!(m["resource"].is_null());

    // Discovery binds the only counter of the site.
    let d = call(
        &app,
        "POST",
        &format!("{sources}/metrika/discover"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(d.status, StatusCode::OK, "{:?}", d.body);
    assert_eq!(d.body["view"]["state"], "connected");
    assert_eq!(d.body["view"]["resource"]["id"], "98765432");
    assert_eq!(d.body["view"]["resource"]["name"], "Пиццерия");
    assert_eq!(d.body["view"]["access"], "available");
    assert_eq!(d.body["view"]["note"], "confirmed");
    assert!(d.body["options"].as_array().unwrap().is_empty());

    Mock::given(method("GET"))
        .and(path("/management/v1/counter/98765432"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "counter":{"id":98765432,"name":"Пиццерия","site":"pizza.ru","time_zone_name":"Europe/Moscow"}
        })))
        .mount(&stub)
        .await;
    for (item, events) in [
        ("SKU-GOAT", vec![("detail", 25), ("add", 0)]),
        ("SKU-HAT", vec![("detail", 3), ("purchase", 1)]),
    ] {
        let filters = format!(
            "ym:s:productID=='{item}' AND ym:s:startURLDomain=='pizza.ru' AND ym:s:lastDirectPlatformType=='search'"
        );
        let data: Vec<_> = events
            .into_iter()
            .map(|(event, visits)| {
                json!({
                    "dimensions":[{"name":item},{"name":event}],
                    "metrics":[visits]
                })
            })
            .collect();
        Mock::given(method("GET"))
            .and(path("/stat/v1/data"))
            .and(query_param("filters", filters.clone()))
            .and(query_param("attribution", "last"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "query":{
                    "ids":[98765432],"dimensions":["ym:s:productID","ym:s:productEventType"],
                    "metrics":["ym:s:visits"],"date1":"2026-11-01","date2":"2026-11-07",
                    "filters":filters
                },
                "data":data,"total_rows":data.len(),"sampled":false,"data_lag":10
            })))
            .expect(1)
            .mount(&stub)
            .await;
    }
    let today = chrono::Utc::now().date_naive();
    for (item, name) in [("SKU-GOAT", "Коза"), ("SKU-HAT", "Шапка Коза")] {
        let filters = format!("(ym:s:productID=='{item}') AND ym:s:startURLDomain=='pizza.ru'");
        Mock::given(method("GET")).and(path("/stat/v1/data"))
            .and(query_param("filters",filters.clone()))
            .and(query_param("date1",(today-chrono::TimeDelta::days(90)).to_string()))
            .and(query_param("date2",today.to_string()))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "query":{"ids":[98765432],"dimensions":["ym:s:productID","ym:s:productName"],"metrics":["ym:s:visits"],
                    "date1":today-chrono::TimeDelta::days(90),"date2":today,"filters":filters},
                "data":[{"dimensions":[{"name":item},{"name":name}],"metrics":[1]}],
                "total_rows":1,"sampled":false
            }))).expect(1).mount(&stub).await;
    }
    let c = Some(cookie.as_str());
    let mut created_products = Vec::new();
    for (name, item, cart, purchase) in [
        ("Коза", "SKU-GOAT", json!(0), Value::Null),
        ("Шапка Коза", "SKU-HAT", Value::Null, json!(1)),
    ] {
        let created = call(
            &app,
            "POST",
            &format!("/api/projects/{project}/products"),
            c,
            Some(json!({"name":name})),
            None,
        )
        .await;
        assert_eq!(created.status, StatusCode::CREATED, "{:?}", created.body);
        let product = created.body["id"].as_str().unwrap();
        created_products.push(product.to_owned());
        let root = format!("/api/projects/{project}/products/{product}/metrika");
        let item_path = format!("{root}/ecommerce-item");
        let wrong = call(
            &app,
            "PUT",
            &item_path,
            c,
            Some(json!({"counter_id":"11","item_id":item})),
            None,
        )
        .await;
        assert_eq!(wrong.status, StatusCode::CONFLICT);
        let saved = call(
            &app,
            "PUT",
            &item_path,
            c,
            Some(json!({"counter_id":"98765432","item_id":item})),
            None,
        )
        .await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
        assert_eq!(saved.body["item_id"], item);
        assert!(saved.body["confirmed_at"].is_string());
        let report = call(
            &app,
            "GET",
            &format!("{root}/ecommerce-visits?start=2026-11-01&end=2026-11-07&traffic=search"),
            c,
            None,
            None,
        )
        .await;
        assert_eq!(report.status, StatusCode::OK, "{:?}", report.body);
        assert_eq!(report.body["item_id"], item);
        assert_eq!(report.body["cart_visits"], cart);
        assert_eq!(report.body["purchase_visits"], purchase);
    }

    // Several confirmed historical IDs, including textual ones, refer to one product.
    let goat = &created_products[0];
    let hat = &created_products[1];
    let goat_item = format!("/api/projects/{project}/products/{goat}/metrika/ecommerce-item");
    let hat_item = format!("/api/projects/{project}/products/{hat}/metrika/ecommerce-item");
    let goat_alias = "Коза «тест»";
    let filter = format!("(ym:s:productID=.('SKU-GOAT','{goat_alias}'))");
    for (filter, items, times) in [
        (
            format!("{filter} AND ym:s:startURLDomain=='pizza.ru'"),
            vec![("SKU-GOAT", "Коза"), (goat_alias, "Коза вариант")],
            2,
        ),
        (
            "(ym:s:productID=='SKU-GOAT') AND ym:s:startURLDomain=='pizza.ru'".to_owned(),
            vec![("SKU-GOAT", "Коза")],
            1,
        ),
        (
            "(ym:s:productID=='MISSING') AND ym:s:startURLDomain=='pizza.ru'".to_owned(),
            Vec::new(),
            2,
        ),
    ] {
        let data: Vec<_> = items
            .iter()
            .map(|(item, name)| json!({"dimensions":[{"name":item},{"name":name}],"metrics":[1]}))
            .collect();
        Mock::given(method("GET")).and(path("/stat/v1/data"))
            .and(query_param("filters",filter.clone()))
            .and(query_param("date1","2026-11-01"))
            .and(query_param("date2","2026-11-07"))
            .and(query_param("dimensions","ym:s:productID,ym:s:productName"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "query":{"ids":[98765432],"dimensions":["ym:s:productID","ym:s:productName"],"metrics":["ym:s:visits"],
                    "date1":"2026-11-01","date2":"2026-11-07","filters":filter},
                "data":data,"total_rows":data.len(),"sampled":false
            }))).expect(times).mount(&stub).await;
    }
    let selection = |ids: &[&str]| json!({"item_ids":ids,"start":"2026-11-01","end":"2026-11-07"});
    let verified = call(
        &app,
        "POST",
        &goat_item,
        c,
        Some(json!({"counter_id":"98765432","selection":selection(&["SKU-GOAT",goat_alias])})),
        None,
    )
    .await;
    assert_eq!(verified.status, StatusCode::OK, "{:?}", verified.body);
    assert_eq!(verified.body["candidates"][1]["item_id"], goat_alias);
    assert_eq!(
        verified.body["candidates"][1]["names"],
        json!(["Коза вариант"])
    );
    assert_eq!(verified.body["candidates"][1]["observed"], true);
    let unchanged = call(&app, "GET", &goat_item, c, None, None).await;
    assert_eq!(
        unchanged.body["items"].as_array().unwrap().len(),
        1,
        "verification does not confirm"
    );
    let confirm = |path, ids: &[&str]| {
        call(
            &app,
            "PUT",
            path,
            c,
            Some(
                json!({"counter_id":"98765432","expected_host":"pizza.ru","confirm_items":selection(ids)}),
            ),
            None,
        )
    };
    let confirmed = confirm(&goat_item, &["SKU-GOAT", goat_alias]).await;
    assert_eq!(confirmed.status, StatusCode::OK, "{:?}", confirmed.body);
    assert_eq!(confirmed.body["item_id"], Value::Null);
    assert_eq!(confirmed.body["items"].as_array().unwrap().len(), 2);
    assert_eq!(confirmed.body["items"][1]["source_start"], "2026-11-01");
    assert_eq!(
        confirmed.body["items"][1]["observed_names"],
        json!(["Коза вариант"])
    );
    assert_eq!(
        confirm(&hat_item, &["SKU-GOAT"]).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let hat_saved = call(&app, "GET", &hat_item, c, None, None).await;
    assert_eq!(hat_saved.body["item_id"], "SKU-HAT");
    let absent = call(
        &app,
        "POST",
        &goat_item,
        c,
        Some(json!({"counter_id":"98765432","selection":selection(&["MISSING"])})),
        None,
    )
    .await;
    assert_eq!(absent.status, StatusCode::OK, "{:?}", absent.body);
    assert_eq!(absent.body["candidates"][0]["observed"], false);
    assert_eq!(
        confirm(&goat_item, &["MISSING"]).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    for (event, count) in [("detail", Some(30)), ("add", Some(0)), ("purchase", None)] {
        let filters = format!(
            "EXISTS({filter} AND ym:s:productEventType=='{event}') AND ym:s:startURLDomain=='pizza.ru' AND ym:s:lastDirectPlatformType=='search'"
        );
        let data = count
            .map(|count| vec![json!({"dimensions":[],"metrics":[count]})])
            .unwrap_or_default();
        Mock::given(method("GET")).and(path("/stat/v1/data"))
            .and(query_param("filters",filters.clone()))
            .and(query_param("metrics","ym:s:visits"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "query":{"ids":[98765432],"dimensions":[],"metrics":["ym:s:visits"],"date1":"2026-11-01","date2":"2026-11-07","filters":filters},
                "data":data,"total_rows":data.len(),"totals":[count.unwrap_or(0)],"sampled":false,"data_lag":10
            }))).expect(1).mount(&stub).await;
    }
    let combined = call(&app,"GET",&format!("/api/projects/{project}/products/{goat}/metrika/ecommerce-visits?start=2026-11-01&end=2026-11-07&traffic=search"),c,None,None).await;
    assert_eq!(combined.status, StatusCode::OK, "{:?}", combined.body);
    assert_eq!(combined.body["item_ids"], json!(["SKU-GOAT", goat_alias]));
    assert_eq!(combined.body["detail_visits"], 30);
    assert_eq!(combined.body["cart_visits"], 0);
    assert_eq!(combined.body["purchase_visits"], Value::Null);
    let removed = call(
        &app,
        "PUT",
        &goat_item,
        c,
        Some(json!({"counter_id":"98765432","remove_item_id":goat_alias})),
        None,
    )
    .await;
    assert_eq!(removed.status, StatusCode::OK, "{:?}", removed.body);
    assert_eq!(removed.body["item_id"], "SKU-GOAT");
    assert_eq!(removed.body["items"].as_array().unwrap().len(), 1);

    // An expiring grant is refreshed and sealed again before the next read.
    sqlx::query("update oauth_accounts set expires_at = now()")
        .execute(&pool)
        .await
        .unwrap();
    let c = call(
        &app,
        "POST",
        &format!("{sources}/metrika/check"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(c.status, StatusCode::OK, "{:?}", c.body);
    assert_eq!(c.body["state"], "connected");
    assert!(c.body["checked_at"].is_string());

    // A changed site no longer counts the counter as bound.
    let profile = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/profile"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    let version = profile.body["version"].to_string();
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        Some(&cookie),
        Some(json!({"niche": "пицца", "website": "https://other-pizza.ru", "geography": "Москва"})),
        Some(&version),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &sources, Some(&cookie), None, None).await;
    assert_eq!(r.body["sources"][1]["state"], "authorized");
    assert!(r.body["sources"][1]["resource"].is_null());

    // «Отключить»: the grant is gone and revoked at Yandex.
    let other = register(&app, "ya-metrika-other@example.com").await;
    let r = call(
        &app,
        "DELETE",
        &format!("{sources}/metrika"),
        Some(&other),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "DELETE",
        &format!("{sources}/metrika"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(&app, "GET", &sources, Some(&cookie), None, None).await;
    assert_eq!(r.body["sources"][1]["state"], "not_connected");
    let d = call(
        &app,
        "POST",
        &format!("{sources}/metrika/discover"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(d.status, StatusCode::CONFLICT);
    assert_eq!(d.body["error"]["code"], "authorization_required");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn yandex_scope_refusal_webmaster_host_and_direct(pool: PgPool) {
    use wiremock::matchers::{body_string_contains, header as h, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};
    let stub = MockServer::start().await;
    let token = |code: &str, body: Value| {
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains(format!("code={code}&")))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
    };
    // Webmaster asked for webmaster:hostinfo but Yandex granted less.
    token(
        "narrow",
        json!({"access_token": "w0", "refresh_token": "r0", "expires_in": 3600, "token_type": "bearer",
               "scope": "login:info"}),
    )
    .mount(&stub)
    .await;
    token(
        "wm",
        json!({"access_token": "wm-token", "refresh_token": "wm-ref", "expires_in": 3600, "token_type": "bearer",
               "scope": "webmaster:hostinfo webmaster:verify"}),
    )
    .mount(&stub)
    .await;
    token(
        "dr",
        json!({"access_token": "dr-token", "refresh_token": "dr-ref", "expires_in": 3600, "token_type": "bearer"}),
    )
    .mount(&stub)
    .await;
    let get = |p: &str, body: Value| {
        Mock::given(method("GET"))
            .and(path(p.to_owned()))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
    };
    Mock::given(method("GET"))
        .and(path("/v4/user"))
        .and(h("Authorization", "OAuth wm-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"user_id": 555})))
        .mount(&stub)
        .await;
    get(
        "/v4/user/555/hosts",
        json!({"hosts": [{"host_id": "https:pizza.ru:443", "ascii_host_url": "https://pizza.ru/", "verified": true}]}),
    )
    .mount(&stub)
    .await;
    let host = "/v4/user/555/hosts/https%3Apizza.ru%3A443";
    get(
        host,
        json!({"host_id": "https:pizza.ru:443", "verified": true}),
    )
    .mount(&stub)
    .await;
    get(
        &format!("{host}/verification"),
        json!({"verification_state": "VERIFIED"}),
    )
    .mount(&stub)
    .await;
    get(
        &format!("{host}/summary"),
        json!({"sqi": 30, "searchable_pages_count": 48, "excluded_pages_count": 2, "site_problems": {"FATAL": 0}}),
    )
    .mount(&stub)
    .await;
    Mock::given(method("POST"))
        .and(path("/json/v5/clients"))
        .and(h("Authorization", "Bearer dr-token"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"result":{"Clients":[{"ClientId":9007199254740993,"Login":"pizza-ads","Currency":"RUB","Type":"CLIENT"}]}}"#,
        ))
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v501/campaigns"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"result":{"Campaigns":[]}}"#))
        .mount(&stub)
        .await;

    let app = yandex_app(pool, &stub.uri());
    let (cookie, project) = yandex_project(&app, "ya-wm@example.com", "pizza.ru").await;
    let sources = format!("/api/projects/{project}/yandex");

    let (url, binding) = yandex_connect(&app, &cookie, &project, "webmaster").await;
    let q = yandex_query(&url);
    assert_eq!(q["scope"], "webmaster:hostinfo webmaster:verify");
    let query = format!("state={}&code=narrow&cid=1", q["state"]);
    let (_, location) = yandex_callback(&app, &query, &[&cookie, &binding]).await;
    assert!(
        location.ends_with("yandex=webmaster&result=permission_missing"),
        "{location}"
    );
    let r = call(&app, "GET", &sources, Some(&cookie), None, None).await;
    assert_eq!(
        r.body["sources"][0]["state"], "not_connected",
        "nothing stored without the scope"
    );

    let (url, binding) = yandex_connect(&app, &cookie, &project, "webmaster").await;
    let query = format!("state={}&code=wm&cid=1", yandex_query(&url)["state"]);
    let (_, location) = yandex_callback(&app, &query, &[&cookie, &binding]).await;
    assert!(location.ends_with("result=authorized"), "{location}");
    let s = call(
        &app,
        "GET",
        &format!("{sources}/webmaster/summary"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(s.status, StatusCode::CONFLICT);
    assert_eq!(s.body["error"]["code"], "binding_required");
    let d = call(
        &app,
        "POST",
        &format!("{sources}/webmaster/discover"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(d.status, StatusCode::OK, "{:?}", d.body);
    assert_eq!(d.body["view"]["state"], "connected");
    assert_eq!(d.body["view"]["account"]["id"], "555");
    assert_eq!(d.body["view"]["resource"]["id"], "https:pizza.ru:443");
    let s = call(
        &app,
        "GET",
        &format!("{sources}/webmaster/summary"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(s.status, StatusCode::OK, "{:?}", s.body);
    assert_eq!(
        (s.body["sqi"].as_u64(), s.body["searchable_pages"].as_u64()),
        (Some(30), Some(48))
    );

    // Direct: the int64 ClientId stays a string; a cabinet without campaigns is not bound.
    let (url, binding) = yandex_connect(&app, &cookie, &project, "direct").await;
    let q = yandex_query(&url);
    assert_eq!(q["scope"], "direct:api");
    let query = format!("state={}&code=dr&cid=1", q["state"]);
    let (_, location) = yandex_callback(&app, &query, &[&cookie, &binding]).await;
    assert!(
        location.ends_with("yandex=direct&result=authorized"),
        "{location}"
    );
    let d = call(
        &app,
        "POST",
        &format!("{sources}/direct/discover"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(d.status, StatusCode::OK, "{:?}", d.body);
    assert_eq!(d.body["error"], "direct_cabinet_empty");
    assert_eq!(d.body["view"]["state"], "authorized");
    assert_eq!(d.body["view"]["account"]["id"], "9007199254740993");
    assert_eq!(d.body["view"]["account"]["role"], "CLIENT");
    assert_eq!(d.body["view"]["error"], "direct_cabinet_empty");

    // «Логин рекламодателя»: a CLIENT that is not CHIEF cannot reach another advertiser.
    let adv = format!("{sources}/direct/advertiser");
    let r = call(
        &app,
        "PUT",
        &adv,
        Some(&cookie),
        Some(json!({"login": "bad login"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"]["code"], "advertiser_login_invalid");
    let r = call(
        &app,
        "PUT",
        &adv,
        Some(&cookie),
        Some(json!({"login": "Shop-Owner"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["error"], "advertiser_outside_account");
    assert_eq!(r.body["view"]["advertiser"], "shop-owner");
}

/// Direct advertiser (docs/integrations/yandex.md «Direct advertiser»): the CHIEF representative names the
/// advertiser it manages; `Client-Login` goes on clients, campaigns and ads; only campaigns whose ads link to the
/// project site are bound; the check keeps the advertiser.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn yandex_direct_managed_advertiser(pool: PgPool) {
    use wiremock::matchers::{body_string_contains, header as h, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};
    let stub = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"access_token": "dr-token", "refresh_token": "dr-ref", "expires_in": 3600, "token_type": "bearer"}),
        ))
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v5/clients"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"result":{"Clients":[{"ClientId":1001,"Login":"rep-login","Currency":"RUB","Type":"CLIENT",
                "Representatives":[{"Login":"rep-login","Role":"CHIEF"}]}]}}"#,
        ))
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v501/clients"))
        .and(h("Client-Login", "k-apple-ru"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"result":{"Clients":[{"ClientId":316033729,"Login":"k-apple-ru","Currency":"RUB","Type":"CLIENT"}]}}"#,
        ))
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v501/campaigns"))
        .and(h("Client-Login", "k-apple-ru"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"result":{"Campaigns":[{
                "Id":71,"Name":"Поиск","State":"ON","Status":"ACCEPTED","Type":"UNIFIED_CAMPAIGN",
                "UnifiedCampaign":{"BiddingStrategy":{"Search":{
                    "BiddingStrategyType":"HIGHEST_POSITION","HighestPosition":{"WeeklySpendLimit":1500000000}
                }}}
            },
                {"Id":72,"Name":"Другой сайт","State":"ON","Status":"ACCEPTED","Type":"TEXT_CAMPAIGN"}]}}"#,
        ))
        .with_priority(1)
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v501/campaigns"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"result":{"Campaigns":[]}}"#))
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v501/ads"))
        .and(h("Client-Login", "k-apple-ru"))
        .and(body_string_contains("TextAdFieldNames"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"result":{"Ads":[
                {"Id":1,"CampaignId":71,"AdGroupId":5,"Type":"TEXT_AD","TextAd":{"Href":"https://pizza.ru/menu?utm_source=y"}},
                {"Id":2,"CampaignId":72,"AdGroupId":6,"Type":"TEXT_AD","TextAd":{"Href":"https://other.ru/"}}]}}"#,
        ))
        .mount(&stub)
        .await;

    let app = yandex_app(pool.clone(), &stub.uri());
    let (cookie, project) = yandex_project(&app, "ya-dr@example.com", "pizza.ru").await;
    let sources = format!("/api/projects/{project}/yandex");
    let (url, binding) = yandex_connect(&app, &cookie, &project, "direct").await;
    let query = format!("state={}&code=dr&cid=1", yandex_query(&url)["state"]);
    let (_, location) = yandex_callback(&app, &query, &[&cookie, &binding]).await;
    assert!(location.ends_with("result=authorized"), "{location}");
    let d = call(
        &app,
        "POST",
        &format!("{sources}/direct/discover"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(d.body["error"], "direct_cabinet_empty");

    let r = call(
        &app,
        "PUT",
        &format!("{sources}/direct/advertiser"),
        Some(&cookie),
        Some(json!({"login": "K-Apple-RU"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert!(r.body["error"].is_null(), "{:?}", r.body);
    let v = &r.body["view"];
    assert_eq!(v["state"], "connected");
    assert_eq!(v["advertiser"], "k-apple-ru");
    assert_eq!(v["account"]["login"], "rep-login");
    assert_eq!(
        v["resource"],
        json!({"id": "316033729", "name": "", "owner": "k-apple-ru", "site": "https://pizza.ru/",
               "client_login": "k-apple-ru", "campaigns": ["71"], "unverified_campaign_count": 1})
    );
    // «Проверить права» finds the same advertiser through Client-Login.
    let c = call(
        &app,
        "POST",
        &format!("{sources}/direct/check"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(c.status, StatusCode::OK, "{:?}", c.body);
    assert_eq!(c.body["state"], "connected");
    assert_eq!(c.body["resource"]["client_login"], "k-apple-ru");
    let snapshot: Value = sqlx::query_scalar(
        "select direct_campaign_status from oauth_accounts where project_id = $1 and source = 'direct'",
    )
    .bind(project.parse::<uuid::Uuid>().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(snapshot["checked_at"].is_string());
    assert_eq!(snapshot["currency"], "RUB");
    let actual_limit = &snapshot["campaigns"][0]["strategies"]["search"]["limit"];
    let amount = actual_limit["amount"]
        .as_str()
        .unwrap()
        .parse::<rust_decimal::Decimal>()
        .unwrap();
    assert_eq!(amount, rust_decimal::Decimal::from(1500));
    assert_eq!(
        snapshot["campaigns"],
        json!([{
            "id":"71","name":"Поиск","state":"ON","status":"ACCEPTED","kind":"UNIFIED_CAMPAIGN",
            "placements":["yandex_search"],
            "strategies":{
                "search":{
                    "strategy":"HIGHEST_POSITION","payment":"clicks","scope":"placement",
                    "limit":{"amount":actual_limit["amount"],"period":{"kind":"week"},"scope":"placement","adaptive":false}
                },
                "network":null
            }
        }])
    );
    // A new authorization keeps the named advertiser.
    let (url, binding) = yandex_connect(&app, &cookie, &project, "direct").await;
    let query = format!("state={}&code=dr&cid=1", yandex_query(&url)["state"]);
    yandex_callback(&app, &query, &[&cookie, &binding]).await;
    let s = call(&app, "GET", &sources, Some(&cookie), None, None).await;
    assert_eq!(s.body["sources"][3]["advertiser"], "k-apple-ru");
    assert_eq!(s.body["sources"][3]["state"], "authorized");
}
// ---------- Gate 4 · report import (docs/domain/02-gates-3-5.md «Import pipeline») ----------

fn eval_direct_search(spend: &str) -> Value {
    json!([{"name": "Отчёт", "rows": [
        ["Отчёт: Статистика по кампании · Размещение в поиске"],
        ["Клиент: ООО Кофейня (coffee-shop)"],
        ["Период: 01.11.2026 - 14.11.2026"],
        ["Часовой пояс: Europe/Moscow"],
        ["Атрибуция: Последний значимый переход"],
        ["Цель: Заявка"],
        ["НДС: без НДС"],
        ["Фильтры отчёта: Тип площадки = Поиск"],
        ["№ Кампании", "Кампания", "№ Группы", "№ Объявления", "Тип площадки", "Показы", "Клики", "CTR, %", "Расход, ₽", "Конверсии", "CPA"],
        ["7123456", "Кофе зерно", "551", "9001", "Поиск", "1 200", "60", "5", spend, "3", "1000,17"],
        ["7123456", "Кофе зерно", "552", "9002", "Поиск", "800", "20", "2,5", "1500", "0", "-"],
        ["Итого", "", "", "", "", "2000", "80", "4", "4500,50", "3", ""]
    ]}])
}

async fn eval_post(app: &Router, cookie: &str, uri: &str, body: Value) -> Res {
    call(app, "POST", uri, Some(cookie), Some(body), None).await
}

/// #308: the linked source is an exact saved import and confirmed page slice,
/// including a superseded revision on the same dates; opening has no writes.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_exact_direct_reports_preserve_saved_scope_and_versions(pool: PgPool) {
    let app = app(pool.clone(), true);
    let cookie = register(&app, "exact-direct-report@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let root = format!("/api/projects/{project}");
    let base = format!("{root}/evaluation");
    let product = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({"name":"Коза","continuum":"pure_product"})),
        None,
    )
    .await;
    let product = product.body["id"].as_str().unwrap();
    let service = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({"name":"Установка","continuum":"pure_service"})),
        None,
    )
    .await;
    let service = service.body["id"].as_str().unwrap();
    let configured = call(&app,"PUT",&format!("{root}/marketing-system"),c,Some(json!({"platform":{"fixed":{"catalog":"https://shop.example/catalog"},"products":{product:"https://shop.example/goat",service:"https://shop.example/service"}},"infra":[],"channels":[]})),Some("0")).await;
    assert_eq!(configured.status, StatusCode::OK, "{:?}", configured.body);
    let submit = |external: &'static str,
                  placement: &'static str,
                  start: u32,
                  end: u32,
                  spend: String,
                  mode: &'static str| {
        let app = &app;
        let cookie = &cookie;
        let base = &base;
        async move {
            let mut sheets = eval_direct_search(&spend);
            let rows = sheets[0]["rows"].as_array_mut().unwrap();
            rows[2][0] = json!(format!("Период: {start:02}.12.2026 - {end:02}.12.2026"));
            let network = placement == "yandex_rsya";
            let label = if network { "РСЯ" } else { "Поиск" };
            if network {
                rows[0][0] = json!("Отчёт: API Директа · РСЯ · Эффективность");
            }
            rows[7][0] = json!(format!("Фильтры отчёта: Тип площадки = {label}"));
            for row in &mut rows[9..11] {
                row[0] = json!(external);
                row[1] = json!("Одинаковое название");
                row[4] = json!(label);
            }
            let entry = json!({"tool":placement,"product_id":null});
            let preview = eval_post(
                app,
                cookie,
                &format!("{base}/imports/preview"),
                json!({"file_name":"fixture.xlsx","sheets":sheets,"entry":entry}),
            )
            .await;
            let mut meta = preview.body["report"]["meta"].clone();
            assert!(meta.is_object(), "{:?}", preview.body);
            meta["confirmed"] = json!(true);
            let saved = eval_post(app,cookie,&format!("{base}/imports"),json!({"file_name":"fixture.xlsx","sheets":sheets,"entry":entry,"meta":meta,"mode":mode})).await;
            assert!(
                matches!(
                    saved.body["outcome"]["kind"].as_str(),
                    Some("imported" | "updated")
                ),
                "{:?}",
                saved.body
            );
            saved.body["import_id"].as_str().unwrap().to_owned()
        }
    };
    let mut fixtures = Vec::new();
    for (external, placement, owner, count) in [
        ("7123456", "yandex_search", None, 2),
        ("7123456", "yandex_rsya", None, 2),
        ("7123457", "yandex_search", Some(product), 4),
        ("7123457", "yandex_rsya", Some(product), 4),
        ("7123458", "yandex_search", Some(service), 1),
    ] {
        for index in 0..count {
            let end = 8 + index;
            let spend = 2000 + index * 100;
            let report = submit(external, placement, 5, end, spend.to_string(), "skip").await;
            fixtures.push((
                external,
                placement,
                owner,
                report,
                5,
                end,
                spend + 1500,
                false,
                false,
            ));
        }
    }
    let old = fixtures
        .iter_mut()
        .find(|row| row.0 == "7123457" && row.1 == "yandex_search" && row.5 == 8)
        .unwrap();
    old.7 = true;
    let revised = submit("7123457", "yandex_search", 5, 8, "2800".into(), "update").await;
    // The local fixture's revised import represents an already saved API version.
    sqlx::query("update evaluation_imports set source='api' where id=$1")
        .bind(revised.parse::<uuid::Uuid>().unwrap())
        .execute(&pool)
        .await
        .unwrap();
    fixtures.push((
        "7123457",
        "yandex_search",
        Some(product),
        revised,
        5,
        8,
        4300,
        false,
        true,
    ));
    let data = call(&app, "GET", &format!("{base}/data"), c, None, None).await;
    let campaign = |external: &str| {
        data.body["registry"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["external_id"] == external)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    for (external, placement, owner) in [
        ("7123456", "yandex_search", None),
        ("7123456", "yandex_rsya", None),
        ("7123457", "yandex_search", Some(product)),
        ("7123457", "yandex_rsya", Some(product)),
        ("7123458", "yandex_search", Some(service)),
    ] {
        let page = owner.map_or_else(|| "fixed:catalog".to_owned(), |id| format!("product:{id}"));
        let url = if owner == Some(product) {
            "https://shop.example/goat"
        } else if owner == Some(service) {
            "https://shop.example/service"
        } else {
            "https://shop.example/catalog"
        };
        let confirm = call(&app,"PUT",&format!("{base}/registry/{}/landings?placement={placement}",campaign(external)),c,Some(json!({"level":"campaign","entity_id":"","page_key":page,"checked_url":url,"same_destination":true})),None).await;
        assert_eq!(confirm.status, StatusCode::OK, "{:?}", confirm.body);
    }
    let count = || async {
        sqlx::query_scalar::<_, i64>("select count(*) from evaluation_imports where project_id=$1")
            .bind(project.parse::<uuid::Uuid>().unwrap())
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    let before = count().await;
    let mut links = std::collections::BTreeSet::new();
    for (external, placement, owner, report, start, end, spend, historical, from_api) in &fixtures {
        let page = owner.map_or_else(|| "fixed:catalog".to_owned(), |id| format!("product:{id}"));
        let product_query = owner.map_or_else(String::new, |id| format!("&product_id={id}"));
        let url = format!(
            "{base}/direct-report/{report}?campaign_id={}&placement={placement}&page_key={page}&period_start=2026-12-{start:02}&period_end=2026-12-{end:02}{product_query}",
            campaign(external)
        );
        assert!(links.insert(url.clone()));
        let exact = call(&app, "GET", &url, c, None, None).await;
        assert_eq!(exact.status, StatusCode::OK, "{:?}", exact.body);
        assert_eq!(exact.body["report_id"], report.as_str());
        assert_eq!(exact.body["campaign_id"], campaign(external));
        assert_eq!(exact.body["external_id"], *external);
        assert_eq!(exact.body["account_id"], "coffee-shop");
        assert_eq!(exact.body["page"]["key"], page);
        assert_eq!(
            exact.body["result"]["period_end"],
            format!("2026-12-{end:02}")
        );
        assert_eq!(exact.body["result"]["spend"], spend.to_string());
        assert_eq!(exact.body["historical"], *historical);
        assert_eq!(exact.body["from_api"], *from_api);
        assert_eq!(exact.body["vat"], "без НДС");
    }
    assert_eq!(fixtures.iter().filter(|row| row.2.is_none()).count(), 4);
    assert_eq!(
        fixtures.iter().filter(|row| row.2 == Some(product)).count(),
        9
    );
    assert_eq!(count().await, before);
    let valid = links.iter().next().unwrap();
    let outsider = register(&app, "exact-direct-report-outsider@example.com").await;
    assert_eq!(
        call(&app, "GET", valid, Some(&outsider), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let foreign = new_project(&app, &cookie).await;
    assert_eq!(
        call(
            &app,
            "GET",
            &valid.replace(&project, &foreign),
            c,
            None,
            None
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let (path, query) = valid.split_once('?').unwrap();
    let missing = format!("{base}/direct-report/{}?{query}", uuid::Uuid::new_v4());
    assert_ne!(missing, format!("{path}?{query}"));
    assert_eq!(
        call(&app, "GET", &missing, c, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    let wrong = valid.replace("period_start=2026-12-05", "period_start=2026-12-06");
    assert_eq!(
        call(&app, "GET", &wrong, c, None, None).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(count().await, before);
}

/// Gate 5 · immutable page and campaign projections reuse the exact Gate 4 baseline.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn forecasting_locks_company_and_product_campaigns_before_launch(pool: PgPool) {
    use chrono::{Days, Utc};
    use uuid::Uuid;

    let app = app(pool.clone(), true);
    let cookie = register(&app, "scoped-forecast@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let project_id: Uuid = project.parse().unwrap();
    let root = format!("/api/projects/{project}");
    let eval = format!("{root}/evaluation");
    let r = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({"name":"Коза"})),
        None,
    )
    .await;
    let product = r.body["id"].as_str().unwrap();
    let product_id: Uuid = product.parse().unwrap();
    let catalog = "https://shop.example/kollekcii";
    let landing = "https://shop.example/simvol-2027-koza";
    let r = call(
        &app, "PUT", &format!("{root}/marketing-system"), c,
        Some(json!({"platform":{"fixed":{"catalog":catalog},"products":{product:landing}},"infra":[],"channels":[]})),
        Some("0"),
    ).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let today = guru_domain::passport_metrics::control_day(Utc::now());
    let (start, end) = (today + Days::new(3), today + Days::new(9));
    let before = (today - Days::new(14), today - Days::new(8));
    let mut sheets = eval_direct_search("2000");
    let rows = sheets[0]["rows"].as_array_mut().unwrap();
    rows[2][0] = json!(format!("Период: {} - {}", before.0, before.1));
    rows[7][0] = json!("Фильтры отчёта: API Директа, все кампании кабинета, Тип площадки = Поиск");
    rows[10][0] = json!("7123457");
    rows[10][1] = json!("Коза");
    rows[10][8] = json!("1000");
    rows[11][8] = json!("3000");
    let entry = json!({"tool":"yandex_search","product_id":null});
    let preview = eval_post(
        &app,
        &cookie,
        &format!("{eval}/imports/preview"),
        json!({
            "file_name":"baseline.xlsx","sheets":sheets,"entry":entry,
        }),
    )
    .await;
    let mut meta = preview.body["report"]["meta"].clone();
    assert!(meta.is_object(), "{:?}", preview.body);
    meta["confirmed"] = json!(true);
    let report = eval_post(
        &app,
        &cookie,
        &format!("{eval}/imports"),
        json!({
            "file_name":"baseline.xlsx","sheets":sheets,"entry":entry,"meta":meta,"mode":"skip",
        }),
    )
    .await;
    assert_eq!(
        report.body["outcome"]["kind"], "imported",
        "{:?}",
        report.body
    );
    let registry = call(&app, "GET", &format!("{eval}/data"), c, None, None).await;
    let registry = registry.body["registry"].as_array().unwrap();
    let campaign = |external| {
        registry
            .iter()
            .find(|row| row["external_id"] == external)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let company_campaign = campaign("7123456");
    let product_campaign = campaign("7123457");
    for (id, group, key, url) in [
        (
            &company_campaign,
            "551",
            "fixed:catalog".to_owned(),
            catalog,
        ),
        (
            &product_campaign,
            "552",
            format!("product:{product}"),
            landing,
        ),
    ] {
        let r = call(
            &app, "PUT", &format!("{eval}/registry/{id}/landings?placement=yandex_search"), c,
            Some(json!({"level":"group","entity_id":group,"page_key":key,"checked_url":url,"same_destination":true})), None,
        ).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }

    let basis = "API Директа, все кампании кабинета, Тип площадки = Поиск";
    let company_plan = Uuid::new_v4();
    let group = Uuid::new_v4();
    sqlx::query("insert into product_paid_plan_versions (id,project_id,placement,company_key,snapshot)
        values ($1,$2,'yandex_search',$3,$4)")
        .bind(company_plan).bind(project_id).bind(group.to_string()).bind(json!({
            "group_id":group,"placement":"yandex_search","page":{"key":"fixed:catalog","name":"Коллекции","url":catalog},
            "period":{"start":start,"end":end},"goal":{"id":"123","name":"Заявка","counter":"456"},
            "launch_version":1,"budget":"4000","comparison":{"coverage":basis,"time_zone":"Europe/Moscow","vat_mode":"без НДС"},
        })).execute(&pool).await.unwrap();
    let product_plan = Uuid::new_v4();
    sqlx::query("insert into product_paid_plan_versions (id,project_id,product_id,placement,snapshot)
        values ($1,$2,$3,'yandex_search',$4)")
        .bind(product_plan).bind(project_id).bind(product_id).bind(json!({
            "product_id":product,"landing_url":landing,"placement":"yandex_search","groups":[],
            "forecast":{"period_start":start,"period_end":end,"spend":2000,"missing":[]},
            "context":{"currency":"RUB","time_zone":"Europe/Moscow","conversion_definition":"Заявка",
                "attribution_model":"Последний значимый переход","vat_mode":"без НДС","coverage":basis},
            "goal":{"id":"123","name":"Заявка","counter_id":"456","current_counter":true,"conversion_confirmed":true}
        })).execute(&pool).await.unwrap();

    let product_goal = format!("{root}/products/{product}/goal");
    let r = call(
        &app,
        "PUT",
        &product_goal,
        c,
        Some(json!({"metric":"leads","mode":"weekly","start":start,"weeks":"1","target":"10"})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "PUT",
        &format!("{root}/forecast/products/{product}/period"),
        c,
        Some(json!({"key":"plan","value":product_plan})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let company = format!("{root}/forecast/campaign-locks");
    let product_route = format!("{company}?product_id={product}");
    let company_report = format!("{root}/report");
    let product_report = format!("{root}/report?product={product}");
    let assert_report = async |path: &str, lock: &Value| {
        let report = call(&app, "GET", path, c, None, None).await;
        assert_eq!(report.status, StatusCode::OK, "{:?}", report.body);
        let frozen: Vec<_> = report.body["campaign_comparisons"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["forecast_id"] != Value::Null)
            .collect();
        assert_eq!(frozen.len(), 1, "{:?}", report.body);
        let row = frozen[0];
        let snapshot = &lock["snapshot"];
        assert_eq!(row["forecast_id"], lock["id"]);
        assert_eq!(row["forecast_at"], lock["locked_at"]);
        assert_eq!(row["forecast_plan_id"], snapshot["plan_id"]);
        assert_eq!(row["scope"], snapshot["scope"]);
        assert_eq!(row["period"], snapshot["period"]);
        assert_eq!(row["goal"]["schedule"], snapshot["goal"]["schedule"]);
        let metrics = row["metrics"].as_array().unwrap();
        for value in snapshot["values"].as_array().unwrap() {
            let actual = metrics
                .iter()
                .find(|row| row["metric"] == value["metric"])
                .unwrap();
            assert_eq!(actual["forecast"], value["value"]);
            assert_eq!(actual["forecast_unit"], value["unit"]);
        }
    };
    let mut frozen_reports = Vec::new();
    for (route, report_route, plan, id, wrong_campaign, url, clicks) in [
        (
            &company,
            &company_report,
            company_plan,
            &company_campaign,
            &product_campaign,
            catalog,
            "120",
        ),
        (
            &product_route,
            &product_report,
            product_plan,
            &product_campaign,
            &company_campaign,
            landing,
            "40",
        ),
    ] {
        let view = call(&app, "GET", route, c, None, None).await;
        assert_eq!(view.status, StatusCode::OK, "{:?}", view.body);
        let candidate = &view.body["candidate"];
        assert_eq!(
            candidate["snapshot"]["plan_id"],
            json!(plan),
            "{:?}",
            view.body
        );
        assert_eq!(candidate["snapshot"]["scope"]["page_url"], url);
        assert_eq!(
            candidate["snapshot"]["baseline_report_id"],
            report.body["import_id"]
        );
        let values = candidate["snapshot"]["values"].as_array().unwrap();
        assert_eq!(
            values
                .iter()
                .find(|row| row["metric"] == "paid_clicks")
                .unwrap()["value"],
            clicks
        );
        assert!(
            !values
                .iter()
                .any(|row| row["metric"] == "qualified_leads" || row["metric"] == "paid_orders")
        );
        let request =
            json!({"plan_id": plan, "campaign_id": id, "revision": candidate["revision"]});
        let mut wrong = request.clone();
        wrong["campaign_id"] = json!(wrong_campaign);
        assert_eq!(
            call(&app, "POST", route, c, Some(wrong), None).await.status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let first = call(&app, "POST", route, c, Some(request.clone()), None).await;
        assert_eq!(first.status, StatusCode::OK, "{:?}", first.body);
        let retry = call(&app, "POST", route, c, Some(request), None).await;
        assert_eq!(retry.body, first.body);
        let view = call(&app, "GET", route, c, None, None).await;
        assert_eq!(view.body["locks"], json!([first.body]));
        assert_report(report_route, &first.body).await;
        frozen_reports.push((report_route, first.body));
    }

    let saved = call(&app, "GET", &product_route, c, None, None).await;
    assert_eq!(saved.body["locks"][0]["snapshot"]["goal"]["version"], 1);
    let changed = call(
        &app,
        "PUT",
        &product_goal,
        c,
        Some(json!({"metric":"leads","mode":"weekly","start":start,"weeks":"1","target":"20"})),
        Some("1"),
    )
    .await;
    assert_eq!(changed.status, StatusCode::OK, "{:?}", changed.body);
    let latest = call(&app, "GET", &product_route, c, None, None).await;
    assert_eq!(latest.body["candidate"]["snapshot"]["goal"]["version"], 2);
    assert_eq!(latest.body["locks"], saved.body["locks"]);

    let earlier = Uuid::new_v4();
    sqlx::query(
        "insert into product_paid_plan_versions (id,project_id,placement,company_key,snapshot)
        select $1,project_id,placement,$2,snapshot || jsonb_build_object('period',$3::jsonb)
        from product_paid_plan_versions where id=$4",
    )
    .bind(earlier)
    .bind(earlier.to_string())
    .bind(json!({"start":today - Days::new(1),"end":today + Days::new(5)}))
    .bind(company_plan)
    .execute(&pool)
    .await
    .unwrap();
    let r = call(
        &app,
        "PUT",
        &format!("{root}/forecast/company/period"),
        c,
        Some(json!({"key":"plan","value":earlier})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let late = call(&app, "GET", &company, c, None, None).await;
    assert_eq!(late.body["block"], "started");
    assert_eq!(late.body["locks"].as_array().unwrap().len(), 1);
    let refused = call(
        &app,
        "POST",
        &company,
        c,
        Some(json!({"plan_id":earlier,"campaign_id":company_campaign,"revision":"outdated"})),
        None,
    )
    .await;
    assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);

    let product_learning = call(
        &app,
        "GET",
        &format!("{root}/forecast/products/{product}/learning"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(product_learning.body["locks"], json!([]));
    for (report_route, lock) in frozen_reports {
        assert_report(report_route, &lock).await;
    }

    // Keep the approved «без НДС» plan fixed while the report changes to «с НДС».
    let historical = Uuid::new_v4();
    sqlx::query(
        "insert into product_paid_plan_versions (id,project_id,placement,company_key,snapshot)
         select $1,project_id,placement,$2,snapshot || jsonb_build_object('period',$3::jsonb)
         from product_paid_plan_versions where id=$4",
    )
    .bind(historical)
    .bind(historical.to_string())
    .bind(json!({"start":before.0,"end":before.1}))
    .bind(company_plan)
    .execute(&pool)
    .await
    .unwrap();
    let campaign_id = company_campaign.parse::<Uuid>().unwrap();
    let landing_id = sqlx::query_scalar(
        "select id from evaluation_campaign_landings
          where campaign_id = $1 and placement = 'yandex_search' and page_key = 'fixed:catalog'",
    )
    .bind(campaign_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        guru_db::evaluation_plans::set_approved_link(
            &pool,
            guru_db::evaluation_plans::ApprovedLinkInput {
                project_id,
                campaign_id,
                placement: "yandex_search",
                period_slot: &format!("{}/{}", before.0, before.1),
                version_id: historical,
                landing_id,
            },
        )
        .await
        .unwrap()
    );
    let company_forecast = format!("{root}/forecast/company");
    let selected = call(
        &app,
        "PUT",
        &format!("{company_forecast}/period"),
        c,
        Some(json!({"key":"plan","value":historical})),
        None,
    )
    .await;
    assert_eq!(selected.status, StatusCode::OK, "{:?}", selected.body);
    assert_eq!(selected.body["inputs"]["budget"], "4000");
    assert_eq!(
        selected.body["plan_context"]["plan_budget_vat_mismatch"],
        false
    );
    let report_id = report.body["import_id"]
        .as_str()
        .unwrap()
        .parse::<Uuid>()
        .unwrap();
    sqlx::query(
        "update evaluation_imports
            set meta = jsonb_set(meta, '{meta,vat}', $2)
          where id = $1",
    )
    .bind(report_id)
    .bind(json!("с НДС"))
    .execute(&pool)
    .await
    .unwrap();
    let incompatible = call(&app, "GET", &company_forecast, c, None, None).await;
    assert_eq!(
        incompatible.status,
        StatusCode::OK,
        "{:?}",
        incompatible.body
    );
    assert_eq!(
        incompatible.body["plan_context"]["active_plan_version"],
        json!(historical)
    );
    assert_eq!(incompatible.body["plan_context"]["plan_budget"], "4000");
    assert_eq!(
        incompatible.body["plan_context"]["plan_budget_vat_mismatch"],
        true
    );
    assert_eq!(incompatible.body["inputs"]["budget"], Value::Null);
}

/// #57: link the same eligible version in both gates without comparing another placement or all-goals conversions.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_business_manual_outcomes_follow_exact_confirmed_cohort(pool: PgPool) {
    let app = app(pool.clone(), true);
    let cookie = register(&app, "business-evidence@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let root = format!("/api/projects/{project}");
    let base = format!("{root}/evaluation");
    let category = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Подарки"})),
        None,
    )
    .await;
    let product = call(
        &app, "POST", &format!("{root}/products"), c,
        Some(json!({"name":"Коза","continuum":"pure_product","primary_category_id":category.body["id"]})), None,
    ).await;
    let product = product.body["id"].as_str().unwrap();
    let hat = call(&app, "POST", &format!("{root}/products"), c,
        Some(json!({"name":"Шапка Коза","continuum":"pure_product","primary_category_id":category.body["id"]})), None).await;
    assert!(hat.status.is_success(), "{:?}", hat.body);
    let hat = hat.body["id"].as_str().unwrap();
    let landing = "https://shop.example/simvol-2027-koza";
    let config = call(
        &app,
        "PUT",
        &format!("{root}/marketing-system"),
        c,
        Some(json!({"platform":{"products":{product:landing}},"infra":[],"channels":[]})),
        Some("0"),
    )
    .await;
    assert_eq!(config.status, StatusCode::OK, "{:?}", config.body);

    let mut sheets = eval_direct_search("2000");
    let rows = sheets[0]["rows"].as_array_mut().unwrap();
    rows[2][0] = json!("Период: 01.11.2026 - 07.11.2026");
    rows[5][0] = json!("Цель: Ecommerce: покупка");
    rows[9][9] = json!("4");
    rows.remove(10);
    rows[10] = json!([
        "Итого",
        "",
        "",
        "",
        "",
        "1200",
        "60",
        "5",
        "2000",
        "4",
        "500"
    ]);
    let entry = json!({"tool":"yandex_search","product_id":null});
    let preview = eval_post(
        &app,
        &cookie,
        &format!("{base}/imports/preview"),
        json!({"file_name":"report.xlsx","sheets":sheets,"entry":entry}),
    )
    .await;
    let mut meta = preview.body["report"]["meta"].clone();
    assert!(meta.is_object(), "{:?}", preview.body);
    meta["confirmed"] = json!(true);
    let report = eval_post(
        &app,
        &cookie,
        &format!("{base}/imports"),
        json!({"file_name":"report.xlsx","sheets":sheets,"entry":entry,"meta":meta,"mode":"skip"}),
    )
    .await;
    assert_eq!(
        report.body["outcome"]["kind"], "imported",
        "{:?}",
        report.body
    );
    let data = call(&app, "GET", &format!("{base}/data"), c, None, None).await;
    let campaign = data.body["registry"][0]["id"].as_str().unwrap();
    let linked = call(
        &app,
        "PUT",
        &format!("{base}/registry/{campaign}/landings?placement=yandex_search"),
        c,
        Some(
            json!({"level":"group","entity_id":"551","page_key":format!("product:{product}"),
            "checked_url":landing,"same_destination":true}),
        ),
        None,
    )
    .await;
    assert_eq!(linked.status, StatusCode::OK, "{:?}", linked.body);

    let business = format!("{base}/business");
    let scoped = format!("{business}?product_id={product}");
    let initial = call(&app, "GET", &scoped, c, None, None).await;
    assert_eq!(initial.status, StatusCode::OK, "{:?}", initial.body);
    assert_eq!(initial.body[0]["metrics"]["qualified_leads"], Value::Null);
    let target = initial.body[0]["context"]["target"].clone();
    assert_eq!(target["report_id"], report.body["import_id"]);
    let forecast = format!("{root}/forecast/products/{product}");
    let forecast_period = format!("{forecast}/period");
    for (key, value) in [("duration", "7"), ("change", "2026-11-08")] {
        let saved = call(
            &app,
            "PUT",
            &forecast_period,
            c,
            Some(json!({"key":key,"value":value})),
            None,
        )
        .await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    }
    let baseline = call(&app, "GET", &forecast, c, None, None).await;
    assert_eq!(baseline.status, StatusCode::OK, "{:?}", baseline.body);
    assert_eq!(
        baseline.body["inputs"]["baseline"]["status"],
        "paid_scope_unconfirmed"
    );
    assert_eq!(baseline.body["inputs"]["baseline"]["cpl"], Value::Null);

    let plan = uuid::Uuid::new_v4();
    let project_id = project.parse::<uuid::Uuid>().unwrap();
    let product_id = product.parse::<uuid::Uuid>().unwrap();
    let campaign_id = campaign.parse::<uuid::Uuid>().unwrap();
    sqlx::query("insert into product_paid_plan_versions (id,project_id,product_id,placement,snapshot)
                 values ($1,$2,$3,'yandex_search',$4)")
        .bind(plan).bind(project_id).bind(product_id).bind(json!({
            "product_id":product_id,"landing_url":landing,"placement":"yandex_search","groups":[],
            "forecast":{"period_start":"2026-11-09","period_end":"2026-11-15","spend":2200,"missing":[]},
            "context":{"currency":meta["currency"],"time_zone":meta["time_zone"],
                "conversion_definition":meta["conversion_definition"],"attribution_model":meta["attribution"],
                "vat_mode":meta["vat"],"coverage":meta["coverage"]},
            "goal":{"id":"123","name":"Покупка","counter_id":"456","current_counter":true,"conversion_confirmed":true}
        })).execute(&pool).await.unwrap();
    let landing_id = sqlx::query_scalar(
        "select id from evaluation_campaign_landings
          where campaign_id = $1 and placement = 'yandex_search' and product_id = $2",
    )
    .bind(campaign_id)
    .bind(product_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        guru_db::evaluation_plans::set_approved_link(
            &pool,
            guru_db::evaluation_plans::ApprovedLinkInput {
                project_id,
                campaign_id,
                placement: "yandex_search",
                period_slot: "2026-11-09/2026-11-15",
                version_id: plan,
                landing_id,
            }
        )
        .await
        .unwrap()
    );
    let baseline = call(&app, "GET", &forecast, c, None, None).await;
    assert_eq!(baseline.status, StatusCode::OK, "{:?}", baseline.body);
    let no_leads = &baseline.body["inputs"]["baseline"];
    assert_eq!(
        no_leads["period"],
        json!({"start":"2026-11-01","end":"2026-11-07"})
    );
    assert_eq!(
        no_leads["status"], "qualified_lead_evidence_missing",
        "{no_leads:?}"
    );
    assert_eq!(no_leads["cpl"], Value::Null);
    assert!(
        no_leads["facts"][0]["metrics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|metric| { metric["metric"] == "direct_conversions" && metric["value"] == "4" })
    );
    let mut lead = json!({"source":"tilda","lead_id":"L1","date":"2026-11-03",
        "qualification":"qualified","orders":[{"id":"O1","date":"2026-11-03",
        "status":"awaiting_payment","payments":[],"costs":{}}]});
    let save = |target: Value, lead: Value, version: &'static str| {
        let app = &app;
        let scoped = &scoped;
        async move {
            call(
                app,
                "PUT",
                scoped,
                c,
                Some(json!({ "target": target, "lead": lead })),
                Some(version),
            )
            .await
        }
    };
    let mut wrong_placement = target.clone();
    wrong_placement["placement"] = json!("yandex_rsya");
    assert_eq!(
        save(wrong_placement, lead.clone(), "0").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    for _ in 0..2 {
        let saved = save(target.clone(), lead.clone(), "0").await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
        assert_eq!(saved.body["version"], 1);
    }
    let pending = call(&app, "GET", &scoped, c, None, None).await;
    assert_eq!(pending.body[0]["metrics"]["qualified_leads"], 1);
    assert_eq!(pending.body[0]["metrics"]["paid_orders"], Value::Null);
    assert_eq!(pending.body[0]["metrics"]["received"], Value::Null);

    lead["orders"][0]["status"] = json!("confirmed");
    lead["orders"][0]["payments"] = json!([{"id":"P1","date":"2026-11-10","amount":"2000",
        "refunds":[{"id":"R1","date":"2026-11-11","amount":"300"}]}]);
    lead["orders"][0]["costs"] = json!({"goods":"300","packaging":"0","commission":"0",
        "seller_shipping":"0","fixed":"0","taxes":"0","other":"0"});
    let paid = save(target.clone(), lead.clone(), "1").await;
    assert_eq!(paid.status, StatusCode::OK, "{:?}", paid.body);
    assert_eq!(paid.body["version"], 2);
    let mut duplicate = lead.clone();
    duplicate["lead_id"] = json!("L2");
    duplicate["source"] = json!("workshop");
    assert_eq!(
        save(target.clone(), duplicate, "0").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let company = call(&app, "GET", &business, c, None, None).await;
    let product_view = call(&app, "GET", &scoped, c, None, None).await;
    assert_eq!(company.body[0]["metrics"], product_view.body[0]["metrics"]);
    assert_eq!(
        product_view.body[0]["scope_sales"]["paid_orders"],
        Value::Null
    );
    assert_eq!(
        product_view.body[0]["scope_sales"]["paid_order_cost"],
        Value::Null
    );
    let row = &product_view.body[0];
    assert_eq!(row["metrics"]["qualified_leads"], 1);
    assert_eq!(row["metrics"]["paid_orders"], 1);
    assert_eq!(row["metrics"]["received"], "1700");
    assert_eq!(row["metrics"]["qualified_cpl"], row["spend"]);
    assert_eq!(row["net_profit"], Value::Null);

    let closure = format!("{business}/close?product_id={product}");
    let closed = call(
        &app,
        "PUT",
        &closure,
        c,
        Some(json!({
            "target":target,"basis":row["profit_basis"],"period_costs":"10"
        })),
        None,
    )
    .await;
    assert_eq!(
        closed.status,
        StatusCode::NO_CONTENT,
        "{:?} {:?}",
        closed.body,
        row
    );
    let confirmed = call(&app, "GET", &scoped, c, None, None).await;
    assert!(confirmed.body[0]["net_profit"].is_string());

    // A goat campaign acquired the customer, but the verified order contained only a hat.
    lead["orders"][0]["items"] =
        json!([{"id":"I1","product_id":hat,"quantity":"1","amount":"2000","received":"1700"}]);
    lead["orders"][0]["items_complete"] = json!(true);
    let corrected = save(target.clone(), lead.clone(), "2").await;
    assert_eq!(corrected.status, StatusCode::OK, "{:?}", corrected.body);
    let goat = call(&app, "GET", &scoped, c, None, None).await;
    let hat_scope = format!("{business}?product_id={hat}");
    let sold = call(&app, "GET", &hat_scope, c, None, None).await;
    let company = call(&app, "GET", &business, c, None, None).await;
    assert_eq!(goat.body[0]["scope_sales"]["paid_orders"], 0);
    assert_eq!(goat.body[0]["scope_sales"]["paid_order_cost"], Value::Null);
    assert_eq!(sold.body[0]["scope_sales"]["paid_orders"], 1);
    assert_eq!(sold.body[0]["scope_sales"]["received"], "1700");
    assert_eq!(sold.body[0]["scope_sales"]["paid_order_cost"], Value::Null);
    assert_eq!(company.body[0]["metrics"]["paid_orders"], 1);
    assert_eq!(company.body[0]["metrics"]["received"], "1700");
    assert_eq!(
        company.body[0]["net_profit"],
        confirmed.body[0]["net_profit"]
    );
    assert_eq!(goat.body[0]["economics"]["conversion"]["paid"], 0);
    let wrong_scope = call(
        &app,
        "PUT",
        &hat_scope,
        c,
        Some(json!({"target":target,"lead":lead})),
        Some("3"),
    )
    .await;
    assert_eq!(wrong_scope.status, StatusCode::UNPROCESSABLE_ENTITY);

    lead["orders"][0]["payments"][0]["refunds"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"R2","date":"2026-11-13","amount":"100"}));
    assert_eq!(
        save(target.clone(), lead.clone(), "1").await.status,
        StatusCode::CONFLICT
    );
    assert_eq!(
        save(target.clone(), lead.clone(), "3").await.status,
        StatusCode::OK
    );
    let revised = call(&app, "GET", &scoped, c, None, None).await;
    assert_eq!(revised.body[0]["metrics"]["received"], "1600");
    assert_eq!(revised.body[0]["net_profit"], Value::Null);

    let entries: i64 = sqlx::query_scalar("select count(*) from evaluation_business_leads")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(entries, 4);
    for id in ["L3", "L4", "L5"] {
        let saved = save(
            target.clone(),
            json!({
                "source":"workshop","lead_id":id,"date":"2026-11-03",
                "qualification":"qualified","orders":[]
            }),
            "0",
        )
        .await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    }
    let current = call(&app, "GET", &forecast, c, None, None).await;
    let measured = &current.body["inputs"]["baseline"];
    assert_eq!(measured["status"], "comparable", "{measured:?}");
    assert_eq!(measured["cpl"], "500");
    assert_eq!(measured["facts"].as_array().unwrap().len(), 2);
    for (field, wrong, expected, original) in [
        (
            "attribution_model",
            "Первый переход",
            "attribution_mismatch",
            &meta["attribution"],
        ),
        (
            "conversion_definition",
            "Добавление в корзину",
            "conversion_definition_mismatch",
            &meta["conversion_definition"],
        ),
    ] {
        let update_context = |value: Value| {
            sqlx::query(
                "update product_paid_plan_versions
                 set snapshot = jsonb_set(snapshot, array['context', $2], $3)
                 where id = $1",
            )
            .bind(plan)
            .bind(field)
            .bind(value)
            .execute(&pool)
        };
        update_context(json!(wrong)).await.unwrap();
        let incompatible = call(&app, "GET", &forecast, c, None, None).await;
        let baseline = &incompatible.body["inputs"]["baseline"];
        assert_eq!(baseline["status"], expected, "{baseline:?}");
        assert_eq!(baseline["cpl"], Value::Null);
        assert_eq!(baseline["facts"], json!([]));
        update_context(original.clone()).await.unwrap();
    }
    let company_forecast = format!("{root}/forecast/company/period");
    for (key, value) in [("duration", "7"), ("change", "2026-11-08")] {
        let saved = call(
            &app,
            "PUT",
            &company_forecast,
            c,
            Some(json!({"key":key,"value":value})),
            None,
        )
        .await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
        if key == "change" {
            assert_eq!(saved.body["inputs"]["baseline"]["facts"], json!([]));
        }
    }

    let moved = call(
        &app,
        "PUT",
        &forecast_period,
        c,
        Some(json!({"key":"change","value":"2026-11-09"})),
        None,
    )
    .await;
    assert_eq!(moved.body["inputs"]["baseline"]["facts"], json!([]));
    assert_eq!(moved.body["inputs"]["baseline"]["cpl"], Value::Null);
    // A confirmed network report for the same campaign and landing cannot reuse the Search ledger.
    let mut network_sheets = sheets.clone();
    let rows = network_sheets[0]["rows"].as_array_mut().unwrap();
    rows[0][0] = json!("Отчёт: API Директа · РСЯ · Эффективность");
    rows[7][0] = json!("Фильтры отчёта: Тип площадки = РСЯ");
    rows[9][4] = json!("РСЯ");
    let network_entry = json!({"tool":"yandex_rsya","product_id":null});
    let preview = eval_post(
        &app,
        &cookie,
        &format!("{base}/imports/preview"),
        json!({
            "file_name":"network.xlsx","sheets":network_sheets,"entry":network_entry
        }),
    )
    .await;
    let mut network_meta = preview.body["report"]["meta"].clone();
    assert!(network_meta.is_object(), "{:?}", preview.body);
    network_meta["confirmed"] = json!(true);
    let imported = eval_post(&app, &cookie, &format!("{base}/imports"), json!({
        "file_name":"network.xlsx","sheets":network_sheets,"entry":network_entry,"meta":network_meta,"mode":"skip"
    })).await;
    assert_eq!(
        imported.body["outcome"]["kind"], "imported",
        "{:?}",
        imported.body
    );
    let linked = call(&app, "PUT", &format!("{base}/registry/{campaign}/landings?placement=yandex_rsya"), c, Some(json!({
        "level":"group","entity_id":"551","page_key":format!("product:{product}"),"checked_url":landing,"same_destination":true
    })), None).await;
    assert_eq!(linked.status, StatusCode::OK, "{:?}", linked.body);
    let scopes = call(&app, "GET", &scoped, c, None, None).await;
    let network = scopes
        .body
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["context"]["target"]["placement"] == "yandex_rsya")
        .unwrap();
    assert_eq!(network["records"], json!([]));
    assert_eq!(network["metrics"]["paid_orders"], Value::Null);
    let search = scopes
        .body
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["context"]["target"]["placement"] == "yandex_search")
        .unwrap();
    assert_eq!(search["metrics"]["paid_orders"], 1);
    let hats = call(&app, "GET", &hat_scope, c, None, None).await;
    assert_eq!(hats.body.as_array().unwrap().len(), 1);
    assert_eq!(
        hats.body[0]["context"]["target"]["placement"],
        "yandex_search"
    );
    assert_eq!(hats.body[0]["scope_sales"]["paid_orders"], 1);
    // Cancellation removes a sold order, never the retained payment. The existing
    // acquisition and sold-product views still use the same ledger revision.
    lead["orders"][0]["status"] = json!("cancelled");
    let cancelled = save(target.clone(), lead.clone(), "4").await;
    assert_eq!(cancelled.status, StatusCode::OK, "{:?}", cancelled.body);
    let hat_cancelled = call(&app, "GET", &hat_scope, c, None, None).await;
    assert_eq!(hat_cancelled.body[0]["scope_sales"]["received"], "1600");
    assert_eq!(hat_cancelled.body[0]["scope_sales"]["paid_orders"], 0);
    assert_eq!(hat_cancelled.body[0]["scope_sales"]["quantity"], "0");
    assert_eq!(
        hat_cancelled.body[0]["scope_sales"]["paid_order_cost"],
        Value::Null
    );
    lead["orders"][0]["payments"][0]["refunds"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"R3","date":"2026-11-14","amount":"300"}));
    lead["orders"][0]["items"][0]["received"] = json!("1300");
    let refunded = save(target, lead, "5").await;
    assert_eq!(refunded.status, StatusCode::OK, "{:?}", refunded.body);
    let hat_refunded = call(&app, "GET", &hat_scope, c, None, None).await;
    assert_eq!(hat_refunded.body[0]["scope_sales"]["received"], "1300");
    assert_eq!(hat_refunded.body[0]["scope_sales"]["paid_orders"], 0);
    let company = call(&app, "GET", &business, c, None, None).await;
    let company = company
        .body
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["context"]["target"]["placement"] == "yandex_search")
        .unwrap();
    assert_eq!(company["metrics"]["received"], "1300");
    assert_eq!(company["metrics"]["paid_orders"], Value::Null);
    assert_eq!(company["sold_products"][hat]["received"], "1300");
    assert_eq!(company["sold_products"][hat]["paid_orders"], 0);
    let goat = call(&app, "GET", &scoped, c, None, None).await;
    let goat = goat
        .body
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["context"]["target"]["placement"] == "yandex_search")
        .unwrap();
    assert_eq!(goat["metrics"], company["metrics"]);
    assert_eq!(goat["scope_sales"]["received"], "0");
    assert_eq!(goat["scope_sales"]["paid_order_cost"], Value::Null);
    // Gate 4 can inspect a file and an API version of the same confirmed RSYA
    // report independently, while the canonical business cohort remains singular.
    let network_target = network["context"]["target"].clone();
    let pending = save(network_target.clone(), json!({"source":"crm","lead_id":"RSYA-review","date":"2026-11-03","qualification":"unverified","orders":[]}), "0").await;
    assert_eq!(pending.status, StatusCode::OK, "{:?}", pending.body);
    let old_report: uuid::Uuid = network_target["report_id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let api_report = uuid::Uuid::new_v4();
    sqlx::query("insert into evaluation_imports (id,project_id,product_id,kind,source,tool,report_type,search_kind,file_name,status,import_key,import_axis,entity_ids,digest,direct_digest,meta,direct,source_columns,counts,created_by,created_at)
        select $1,project_id,product_id,kind,'api',tool,report_type,search_kind,'api fixture','imported',import_key,import_axis,entity_ids,digest,direct_digest,meta,direct,source_columns,counts,created_by,created_at+interval '1 second' from evaluation_imports where id=$2")
        .bind(api_report).bind(old_report).execute(&pool).await.unwrap();
    sqlx::query("insert into evaluation_rows(import_id,project_id,campaign_id,record) select $1,project_id,campaign_id,jsonb_set(record,'{metrics,spend}','\"2400\"'::jsonb) from evaluation_rows where import_id=$2")
        .bind(api_report).bind(old_report).execute(&pool).await.unwrap();
    sqlx::query("update evaluation_imports set status='superseded',superseded_by=$1 where id=$2")
        .bind(api_report)
        .bind(old_report)
        .execute(&pool)
        .await
        .unwrap();
    let canonical = call(&app, "GET", &scoped, c, None, None).await;
    assert_eq!(canonical.status, StatusCode::OK, "{:?}", canonical.body);
    let rsya = |body: &Value| {
        body.as_array()
            .unwrap()
            .iter()
            .filter(|row| row["context"]["target"]["placement"] == "yandex_rsya")
            .cloned()
            .collect::<Vec<_>>()
    };
    let current = rsya(&canonical.body);
    assert_eq!(current.len(), 1);
    assert_eq!(
        current[0]["context"]["target"]["report_id"],
        json!(api_report)
    );
    assert_eq!(current[0]["metrics"]["unverified_leads"], 1);
    assert_eq!(current[0]["metrics"]["paid_orders"], Value::Null);
    let versions = call(
        &app,
        "GET",
        &format!("{scoped}&variants=true"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(versions.status, StatusCode::OK, "{:?}", versions.body);
    let versions = rsya(&versions.body);
    assert_eq!(versions.len(), 2, "{versions:?}");
    let file = versions
        .iter()
        .find(|row| row["context"]["target"]["report_id"] == json!(old_report))
        .unwrap();
    let api = versions
        .iter()
        .find(|row| row["context"]["target"]["report_id"] == json!(api_report))
        .unwrap();
    assert_eq!(file["report_source"], "file");
    assert_eq!(file["read_only_variant"], true);
    assert_eq!(file["spend"], "2000");
    assert_eq!(api["report_source"], "api");
    assert_eq!(api["spend"], "2400");
    assert_eq!(file["context"]["vat"], api["context"]["vat"]);
    assert_eq!(file["metrics"]["unverified_leads"], 1);
    assert_eq!(file["metrics"]["paid_orders"], Value::Null);
    assert_eq!(file["records"][0]["target"]["report_id"], json!(old_report));
    assert_eq!(
        call(&app, "GET", &scoped, c, None, None).await.body,
        canonical.body
    );
    let outsider = register(&app, "other-business-evidence@example.com").await;
    assert_eq!(
        call(&app, "GET", &scoped, Some(&outsider), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_compares_approved_product_search_plan(pool: PgPool) {
    let app = app(pool.clone(), true);
    let cookie = register(&app, "approved-plan-comparison@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let project_id: uuid::Uuid = project.parse().unwrap();
    let root = format!("/api/projects/{project}");
    let base = format!("{root}/evaluation");
    let category = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Подарки"})),
        None,
    )
    .await;
    let product = call(
        &app, "POST", &format!("{root}/products"), c,
        Some(json!({"name":"Коза","continuum":"pure_product","primary_category_id":category.body["id"]})), None,
    ).await;
    let product = product.body["id"].as_str().unwrap();
    let product_id: uuid::Uuid = product.parse().unwrap();
    let landing = "https://shop.example/simvol-2027-koza";
    let company_page = "https://shop.example/kollekcii";
    let config = call(
        &app,
        "PUT",
        &format!("{root}/marketing-system"),
        c,
        Some(json!({"platform":{"products":{product:landing},"fixed":{"catalog":company_page,"contacts":company_page}},"infra":[],"channels":[]})),
        Some("0"),
    )
    .await;
    assert_eq!(config.status, StatusCode::OK, "{:?}", config.body);

    let load_report = |tool: &'static str| {
        let app = &app;
        let cookie = &cookie;
        let preview = format!("{base}/imports/preview");
        let commit = format!("{base}/imports");
        async move {
            let mut sheets = eval_direct_search("3000");
            let rows = sheets[0]["rows"].as_array_mut().unwrap();
            rows[2][0] = json!("Период: 01.11.2026 - 07.11.2026");
            rows[10][2] = json!("551");
            if tool == "yandex_rsya" {
                rows[0][0] = json!("Отчёт: API Директа · РСЯ · Эффективность");
                rows[7][0] = json!("Фильтры отчёта: Тип площадки = РСЯ");
                rows[9][4] = json!("РСЯ");
                rows[10][4] = json!("РСЯ");
                rows[9][6] = json!("50");
                rows[10][6] = json!("20");
            }
            let entry = json!({"tool":tool,"product_id":null});
            let p = eval_post(
                app,
                cookie,
                &preview,
                json!({"file_name":"report.xlsx","sheets":sheets,"entry":entry}),
            )
            .await;
            let mut meta = p.body["report"]["meta"].clone();
            assert!(meta.is_object(), "{:?}", p.body);
            meta["confirmed"] = json!(true);
            eval_post(
                app,
                cookie,
                &commit,
                json!({"file_name":"report.xlsx","sheets":sheets,
                "entry":entry,"meta":meta,"mode":"skip"}),
            )
            .await
        }
    };
    let search = load_report("yandex_search").await;
    assert_eq!(
        search.body["outcome"]["kind"], "imported",
        "{:?}",
        search.body
    );
    let search_report = search.body["import_id"].as_str().unwrap();
    let network = load_report("yandex_rsya").await;
    assert_eq!(
        network.body["outcome"]["kind"], "imported",
        "{:?}",
        network.body
    );

    let data = call(&app, "GET", &format!("{base}/data"), c, None, None).await;
    let campaign = data.body["registry"][0]["id"].as_str().unwrap();
    for (placement, level, entity) in [
        ("yandex_search", "group", "551"),
        ("yandex_rsya", "campaign", ""),
    ] {
        let linked = call(
            &app,
            "PUT",
            &format!("{base}/registry/{campaign}/landings?placement={placement}"),
            c,
            Some(
                json!({"level":level,"entity_id":entity,"page_key":format!("product:{product}"),
                "checked_url":landing,"same_destination":true}),
            ),
            None,
        )
        .await;
        assert_eq!(linked.status, StatusCode::OK, "{:?}", linked.body);
    }
    let seed = |id: uuid::Uuid, url: &str, approved_at: &str| {
        let pool = &pool;
        let snapshot = json!({
            "product_id":product,"landing_url":url,"placement":"yandex_search","groups":[],
            "forecast":{"period_start":"2026-11-01","period_end":"2026-11-07","impressions":2000,"clicks":100,
                "spend":5000,"conversions":5,"missing":[]},
            "context":{"currency":"RUB","time_zone":"Europe/Moscow","conversion_definition":"Заявка",
                "attribution_model":"Последний значимый переход","vat_mode":"без НДС","coverage":"Тип площадки = Поиск"},
            "goal":{"id":"123","name":"Заявка","counter_id":"456","current_counter":true,"conversion_confirmed":true}
        });
        let approved_at = approved_at
            .parse::<chrono::DateTime<chrono::Utc>>()
            .unwrap();
        async move {
            sqlx::query("insert into product_paid_plan_versions (id, project_id, product_id, placement, approved_at, snapshot)
                values ($1,$2,$3,'yandex_search',$4,$5)")
                .bind(id).bind(project_id).bind(product_id).bind(approved_at).bind(snapshot)
                .execute(pool).await.unwrap();
        }
    };
    let approved = uuid::Uuid::new_v4();
    let too_late = uuid::Uuid::new_v4();
    let wrong_page = uuid::Uuid::new_v4();
    seed(too_late, landing, "2026-11-05T12:00:00Z").await;
    seed(
        wrong_page,
        "https://shop.example/other",
        "2026-10-30T12:00:00Z",
    )
    .await;
    let comparisons =
        format!("{base}/approved-comparisons?placement=yandex_search&report_id={search_report}");
    let metric = |data: &Value, metric: &str| {
        data[0]["metrics"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["metric"] == metric)
            .unwrap()
            .clone()
    };
    let no_plan = call(&app, "GET", &comparisons, c, None, None).await;
    assert_eq!(no_plan.status, StatusCode::OK, "{:?}", no_plan.body);
    assert_eq!(no_plan.body[0]["versions"], json!([]));
    let clicks = metric(&no_plan.body, "clicks");
    assert_eq!(clicks["fact"], "80");
    assert_eq!(clicks["absolute"], Value::Null);
    assert_eq!(clicks["reason"], "no_eligible_plan");

    seed(approved, landing, "2026-10-30T12:00:00Z").await;
    let before = call(&app, "GET", &comparisons, c, None, None).await;
    assert_eq!(before.status, StatusCode::OK, "{:?}", before.body);
    assert_eq!(metric(&before.body, "clicks")["fact"], "80");
    assert_eq!(metric(&before.body, "clicks")["relative"], Value::Null);
    assert_eq!(metric(&before.body, "clicks")["reason"], "no_link");
    assert_eq!(before.body[0]["versions"].as_array().unwrap().len(), 1);
    let link = |tool: &'static str, version: uuid::Uuid| {
        let app = &app;
        let url = format!("{base}/plan-links");
        async move {
            call(
                app,
                "PUT",
                &url,
                c,
                Some(json!({"campaign_id":campaign,"tool":tool,"approved_version_id":version})),
                None,
            )
            .await
        }
    };
    for (tool, id) in [
        ("yandex_search", too_late),
        ("yandex_search", wrong_page),
        ("yandex_rsya", approved),
    ] {
        assert_eq!(
            link(tool, id).await.status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    let saved = link("yandex_search", approved).await;
    assert_eq!(saved.status, StatusCode::NO_CONTENT, "{:?}", saved.body);
    let after = call(&app, "GET", &comparisons, c, None, None).await;
    assert_eq!(after.status, StatusCode::OK, "{:?}", after.body);
    let clicks = metric(&after.body, "clicks");
    assert_eq!(clicks["plan"], "100");
    assert_eq!(clicks["fact"], "80");
    assert_eq!(clicks["absolute"], "-20");
    assert_eq!(
        clicks["relative"]
            .as_str()
            .unwrap()
            .parse::<rust_decimal::Decimal>()
            .unwrap(),
        "-0.2".parse::<rust_decimal::Decimal>().unwrap(),
    );
    let conversions = metric(&after.body, "conversions");
    assert_eq!(conversions["fact"], "3");
    assert_eq!(conversions["relative"], Value::Null);
    assert_eq!(conversions["reason"], "goal");
    let gate3 = call(&app,"GET",&format!("{base}/approved-comparisons?placement=yandex_search&product_id={product}&version_id={approved}"),c,None,None).await;
    assert_eq!(gate3.body[0]["linked_version_id"], approved.to_string());
    let rsya = call(
        &app,
        "GET",
        &format!("{base}/approved-comparisons?placement=yandex_rsya"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(metric(&rsya.body, "clicks")["fact"], "70");
    assert_eq!(metric(&rsya.body, "clicks")["reason"], "no_eligible_plan");
    assert_eq!(rsya.body[0]["linked_version_id"], Value::Null);

    // Gate 6 keeps the Gate 4 deviation until an exact, pre-start forecast is available.
    let new_goal = call(&app, "PUT", &format!("{root}/products/{product}/goal"), c,
        Some(json!({"metric":"leads","mode":"weekly","start":"2026-11-01","weeks":"1","target":"10"})),
        Some("0"),
    ).await;
    assert_eq!(new_goal.status, StatusCode::OK, "{:?}", new_goal.body);
    let report_path = format!("{root}/report?product={product}");
    let search_comparison = |body: &Value| {
        body["campaign_comparisons"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| {
                row["scope"]["tool"] == "yandex_search" && row["report_id"] == search_report
            })
            .unwrap()
            .clone()
    };
    let report = call(&app, "GET", &report_path, c, None, None).await;
    assert_eq!(report.status, StatusCode::OK, "{:?}", report.body);
    let no_forecast = search_comparison(&report.body);
    assert_eq!(no_forecast["goal"], Value::Null);
    let clicks = metric(&json!([no_forecast]), "paid_clicks");
    assert_eq!(clicks["plan_percent"], "-20");
    assert_eq!(clicks["forecast"], Value::Null);
    assert_eq!(clicks["forecast_reason"], "no_forecast");

    // Explicit plan selection captures the goal even without a frozen forecast.
    let selected = call(
        &app,
        "PUT",
        &format!("{root}/forecast/products/{product}/period"),
        c,
        Some(json!({"key":"plan","value":approved})),
        None,
    )
    .await;
    assert_eq!(selected.status, StatusCode::OK, "{:?}", selected.body);
    let report = call(&app, "GET", &report_path, c, None, None).await;
    let bound = search_comparison(&report.body);
    assert_eq!(
        bound["goal"]["schedule"]["total"]
            .as_str()
            .unwrap()
            .parse::<rust_decimal::Decimal>()
            .unwrap(),
        rust_decimal::Decimal::from(10)
    );
    assert_eq!(bound["goal_binding"]["plan_id"], approved.to_string());
    let frozen_goal = bound["goal_binding"]["snapshot"]["goal"].clone();
    // A selected plan reads an existing confirmed published-page observation in the same scope.
    let page = format!("{root}/site-audit/product-pages/{product}");
    let added = call(&app, "POST", &page, c, None, None).await;
    assert_eq!(added.status, StatusCode::OK, "{:?}", added.body);
    let delivery = call(
        &app,
        "PATCH",
        &format!("{page}/fields"),
        c,
        Some(json!({"key":"delivery_description","value":"Доставка за два дня"})),
        None,
    )
    .await;
    assert_eq!(delivery.status, StatusCode::OK, "{:?}", delivery.body);
    let confirmed = call(
        &app,
        "PUT",
        &format!("{page}/sections/delivery/decision"),
        c,
        Some(json!({"decision":"implemented"})),
        None,
    )
    .await;
    assert_eq!(confirmed.status, StatusCode::OK, "{:?}", confirmed.body);
    let checked = chrono::Utc::now();
    let observation = json!({
        "requested_url":landing,"final_url":landing,"canonical":[],"http_status":200,
        "error":null,"checked_at":checked,"fields":[{
            "section":"delivery","key":"delivery_description","expected":"Доставка за два дня",
            "observed":"Доставка за неделю","verdict":"different","critical":true,
            "reason":null,"confirmed_at":checked
        }]
    });
    sqlx::query("insert into published_content_checks(project_id,scope,checked_at,observation) values($1,$2,$3,$4)")
        .bind(project_id).bind(format!("product:{product}")).bind(checked).bind(observation)
        .execute(&pool).await.unwrap();
    let aladdin = format!("{root}/forecast/products/{product}/aladdin");
    let recommendation = call(&app, "GET", &aladdin, c, None, None).await;
    assert_eq!(
        recommendation.status,
        StatusCode::OK,
        "{:?}",
        recommendation.body
    );
    let priority = &recommendation.body["forecast"]["priority"];
    assert_eq!(priority["can_confirm"], true, "{:?}", recommendation.body);
    let context = priority["choice"]["evidence"].as_array().unwrap();
    let delivery = context
        .iter()
        .find(|row| row["kind"] == "delivery_mismatch")
        .expect("confirmed scoped delivery evidence");
    assert_eq!(delivery["certainty"], "confirmed");
    assert_eq!(delivery["field"], "delivery_description");
    assert_eq!(
        delivery["items"],
        json!(["Доставка за два дня", "Доставка за неделю"])
    );
    assert_eq!(priority["accepted"], false);
    assert_eq!(priority["history"], json!([]));
    let recommendation_id = priority["id"].as_str().unwrap();
    let accept = json!({"id": recommendation_id});
    let accepted = call(
        &app,
        "POST",
        &format!("{aladdin}/confirm"),
        c,
        Some(accept.clone()),
        None,
    )
    .await;
    assert_eq!(accepted.status, StatusCode::OK, "{:?}", accepted.body);
    assert_eq!(accepted.body["forecast"]["priority"]["accepted"], true);
    assert_eq!(
        accepted.body["forecast"]["priority"]["history"][0]["iteration"],
        Value::Null
    );
    let retried = call(
        &app,
        "POST",
        &format!("{aladdin}/confirm"),
        c,
        Some(accept),
        None,
    )
    .await;
    assert_eq!(retried.status, StatusCode::OK, "{:?}", retried.body);
    assert_eq!(
        retried.body["forecast"]["priority"]["history"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let changed = call(&app, "PUT", &format!("{root}/products/{product}/goal"), c,
        Some(json!({"metric":"leads","mode":"weekly","start":"2026-11-01","weeks":"1","target":"20"})), Some("1")).await;
    assert_eq!(changed.status, StatusCode::OK, "{:?}", changed.body);
    let updated = call(&app, "GET", &aladdin, c, None, None).await;
    assert_eq!(updated.status, StatusCode::OK, "{:?}", updated.body);
    assert_ne!(
        updated.body["forecast"]["priority"]["id"],
        recommendation_id
    );
    assert_eq!(updated.body["forecast"]["priority"]["accepted"], false);
    assert_eq!(
        updated.body["forecast"]["priority"]["history"][0]["id"],
        recommendation_id
    );

    let reselected = call(
        &app,
        "PUT",
        &format!("{root}/forecast/products/{product}/period"),
        c,
        Some(json!({"key":"plan","value":approved})),
        None,
    )
    .await;
    assert_eq!(reselected.status, StatusCode::OK, "{:?}", reselected.body);
    let report = call(&app, "GET", &report_path, c, None, None).await;
    assert_eq!(
        search_comparison(&report.body)["goal"]["schedule"]["total"]
            .as_str()
            .unwrap()
            .parse::<rust_decimal::Decimal>()
            .unwrap(),
        rust_decimal::Decimal::from(10)
    );
    assert!(
        report.body["campaign_comparisons"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["scope"]["tool"] == "yandex_rsya")
            .all(|row| row["goal_binding"].is_null())
    );

    // A legacy product-wide lock and a lock made after the period started cannot supply numbers.
    let id = uuid::Uuid::new_v4();
    sqlx::query(
        "insert into forecast_learning_locks
        (id,project_id,product_id,content_hash,period_start,period_end,lock,locked_at)
        values ($1,$2,$3,'00000001','2026-11-01','2026-11-07','{}','2026-10-31T12:00:00Z')",
    )
    .bind(id)
    .bind(project_id)
    .bind(product_id)
    .execute(&pool)
    .await
    .unwrap();
    let campaign_id = campaign.parse::<uuid::Uuid>().unwrap();
    let scoped = json!({
        "plan_id":approved,"plan_approved_at":"2026-10-30T12:00:00Z","campaign_id":campaign_id,
        "campaign_name":"Кофе зерно",
        "scope":{"product_id":product_id,"page_key":format!("product:{product}"),"page_name":"Коза",
            "page_url":landing,"source":"direct","tool":"yandex_search","source_id":campaign,
            "account":after.body[0]["account_id"],"campaign_id":after.body[0]["external_id"]},
        "period":{"start":"2026-11-01","end":"2026-11-07"},
        "goal":frozen_goal,
        "basis":{"currency":"RUB","time_zone":"Europe/Moscow","conversion":"Заявка",
            "attribution":"Последний значимый переход","vat":"без НДС","coverage":"Тип площадки = Поиск"},
        "baseline_report_id":uuid::Uuid::new_v4(),"baseline_period":{"start":"2026-10-18","end":"2026-10-24"},
        "baseline_checked_at":"2026-10-25T12:00:00Z","budget":"5000",
        "values":[{"metric":"paid_clicks","unit":"клики","value":"90"},{"metric":"ad_spend","unit":"RUB","value":"5000"}]
    });
    let store = |id, hash: &'static str, locked: &'static str| {
        let pool = &pool;
        let scoped = &scoped;
        async move {
            sqlx::query("insert into forecast_learning_locks
                (id,project_id,product_id,content_hash,period_start,period_end,lock,locked_at,approved_plan_version_id,campaign_id)
                values ($1,$2,$3,$4,'2026-11-01','2026-11-07',$5,$6::text::timestamptz,$7,$8)")
                .bind(id).bind(project_id).bind(product_id).bind(hash).bind(scoped).bind(locked)
                .bind(approved).bind(campaign_id).execute(pool).await.unwrap();
        }
    };
    let late_forecast = uuid::Uuid::new_v4();
    store(late_forecast, "00000002", "2026-11-05T12:00:00Z").await;
    let report = call(&app, "GET", &report_path, c, None, None).await;
    assert_eq!(search_comparison(&report.body)["forecast_id"], Value::Null);

    let forecast_id = uuid::Uuid::new_v4();
    store(forecast_id, "00000003", "2026-10-31T12:00:00Z").await;
    let report = call(&app, "GET", &report_path, c, None, None).await;
    let compared = search_comparison(&report.body);
    assert_eq!(compared["forecast_id"], json!(forecast_id));
    let clicks = metric(&json!([compared]), "paid_clicks");
    assert_eq!(clicks["plan_percent"], "-20");
    assert_eq!(clicks["forecast"], "90");
    assert_eq!(clicks["forecast_difference"], "-10");
    assert_eq!(clicks["forecast_reason"], Value::Null);
    // The change history is attached only by explicit IDs, with one idempotent link.
    let iteration = call(&app, "POST", &format!("{base}/iterations"), c, Some(json!({
        "product_id":product_id,"campaign_id":campaign_id,"change_date":"2026-11-03","level":"budget","after":"Проверка лимита","target_metric":"spend","status":"planned"
    })), None).await;
    assert_eq!(
        iteration.status,
        StatusCode::CREATED,
        "{:?}",
        iteration.body
    );
    let iteration_id = iteration.body["id"].as_str().unwrap();
    let link_body =
        json!({"product_id":product_id,"forecast_id":forecast_id,"iteration_id":iteration_id});
    let refused = call(&app,"POST", &format!("{root}/report/forecast-changes"), c, Some(json!({"product_id":product_id,"forecast_id":late_forecast,"iteration_id":iteration_id})), None).await;
    assert_eq!(
        refused.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{:?}",
        refused.body
    );
    for _ in 0..2 {
        let linked = call(
            &app,
            "POST",
            &format!("{root}/report/forecast-changes"),
            c,
            Some(link_body.clone()),
            None,
        )
        .await;
        assert_eq!(linked.status, StatusCode::NO_CONTENT, "{:?}", linked.body);
    }
    let report = call(&app, "GET", &report_path, c, None, None).await;
    let linked = search_comparison(&report.body);
    assert_eq!(linked["changes"].as_array().unwrap().len(), 1);
    assert_eq!(linked["changes"][0]["id"], iteration_id);
    assert_eq!(linked["changes"][0]["linked"], true);
    assert_eq!(linked["changes"][0]["status"], "planned");
    let pdf_data = report.body["export"].to_string();
    assert!(pdf_data.contains("От плана: -20 (-20%)"), "{pdf_data}");
    assert!(
        pdf_data.contains("От прогноза: -10 (-11.11%)"),
        "{pdf_data}"
    );
    let csv = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("{root}/report/export.csv?product={product}"))
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(csv.status(), StatusCode::OK);
    let body = csv.into_body().collect().await.unwrap().to_bytes();
    let body = std::str::from_utf8(&body).unwrap();
    assert!(body.contains("От плана: -20 (-20%)"), "{body}");
    assert!(body.contains("От прогноза: -10 (-11.11%)"), "{body}");
    assert!(body.contains(&forecast_id.to_string()));
    assert!(body.contains(iteration_id));
    assert!(body.contains("Версия цели 1"));
    // A stored forecast of another goal version remains a separate historic record.
    sqlx::query("update forecast_learning_locks set lock=jsonb_set(lock,'{goal,version}','9'::jsonb) where id=$1").bind(forecast_id).execute(&pool).await.unwrap();
    let mismatch = call(&app, "GET", &report_path, c, None, None).await;
    let compared = search_comparison(&mismatch.body);
    assert_eq!(compared["forecast_id"], Value::Null);
    assert_eq!(
        metric(&json!([compared]), "paid_clicks")["forecast_reason"],
        "goal_mismatch"
    );
    sqlx::query("update forecast_learning_locks set lock=$2 where id=$1")
        .bind(forecast_id)
        .bind(&scoped)
        .execute(&pool)
        .await
        .unwrap();
    let company = call(&app, "GET", &format!("{root}/report"), c, None, None).await;
    assert!(
        !company.body["campaign_comparisons"]
            .to_string()
            .contains(&forecast_id.to_string())
    );

    // #56: once the same campaign page is confirmed in the company scope,
    // Gate 4 can read that approved version without copying it from Gate 3.
    let campaign_id: uuid::Uuid = campaign.parse().unwrap();
    sqlx::query("delete from evaluation_campaign_landings where campaign_id = $1 and placement = 'yandex_search'")
        .bind(campaign_id).execute(&pool).await.unwrap();
    let company_confirmation = call(
        &app,
        "PUT",
        &format!("{base}/registry/{campaign}/landings?placement=yandex_search"),
        c,
        Some(
            json!({"level":"group","entity_id":"551","page_key":"fixed:catalog",
            "checked_url":company_page,"same_destination":true}),
        ),
        None,
    )
    .await;
    assert_eq!(
        company_confirmation.status,
        StatusCode::OK,
        "{:?}",
        company_confirmation.body
    );
    let company_version = |key: &str, url: &str, tool: &str, end: &str| {
        let pool = &pool;
        let id = uuid::Uuid::new_v4();
        let group = uuid::Uuid::new_v4();
        let snapshot = json!({
            "group_id":group,"placement":tool,"page":{"key":key,"name":"Коллекции","url":url},
            "period":{"start":"2026-11-01","end":end},"goal":{"id":"123","name":"Заявка","counter":"456"},
            "launch_version":1,"clicks":100,"conversions":null,"budget":null,
            "shared_budget_id":uuid::Uuid::new_v4()
        });
        let tool = tool.to_owned();
        async move {
            sqlx::query("insert into product_paid_plan_versions (id, project_id, placement, company_key, approved_at, snapshot)
                values ($1,$2,$3,$4,'2026-10-30T12:00:00Z',$5)")
                .bind(id).bind(project_id).bind(tool).bind(group.to_string()).bind(snapshot)
                .execute(pool).await.unwrap();
            id
        }
    };
    let correct =
        company_version("fixed:catalog", company_page, "yandex_search", "2026-11-07").await;
    let alias = company_version(
        "fixed:contacts",
        company_page,
        "yandex_search",
        "2026-11-07",
    )
    .await;
    let bad_url = company_version("fixed:catalog", landing, "yandex_search", "2026-11-07").await;
    let bad_placement =
        company_version("fixed:catalog", company_page, "yandex_rsya", "2026-11-07").await;
    let other_period =
        company_version("fixed:catalog", company_page, "yandex_search", "2026-11-12").await;
    for id in [alias, bad_url, bad_placement, other_period, approved] {
        assert_eq!(
            link("yandex_search", id).await.status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    let company_comparisons = format!("{comparisons}&company_only=true");
    let before = call(&app, "GET", &company_comparisons, c, None, None).await;
    assert_eq!(before.status, StatusCode::OK, "{:?}", before.body);
    assert_eq!(before.body[0]["versions"].as_array().unwrap().len(), 1);
    assert_ne!(
        before.body[0]["versions"][0]["id"],
        other_period.to_string()
    );
    let saved = link("yandex_search", correct).await;
    assert_eq!(saved.status, StatusCode::NO_CONTENT, "{:?}", saved.body);
    let after = call(&app, "GET", &company_comparisons, c, None, None).await;
    assert_eq!(after.status, StatusCode::OK, "{:?}", after.body);
    assert_eq!(after.body[0]["linked_version_id"], correct.to_string());
    assert_eq!(after.body[0]["product_id"], Value::Null);
    assert_eq!(after.body[0]["page_key"], "fixed:catalog");
    let clicks = metric(&after.body, "clicks");
    assert_eq!(clicks["plan"], "100");
    assert_eq!(clicks["fact"], "80");
    assert_eq!(clicks["absolute"], "-20");
    assert_eq!(
        clicks["relative"].as_str().unwrap().parse::<f64>().unwrap(),
        -0.2
    );
    assert_eq!(metric(&after.body, "spend")["plan"], Value::Null);
}

/// #52: publisher-confirmed landing links only attribute detail and are isolated by Direct account and network.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_registry_landing_attribution(pool: PgPool) {
    use guru_integrations::secrets::{TokenCipher, aad};
    use wiremock::matchers::{body_partial_json, method, path as stub_path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let direct_stub = MockServer::start().await;
    let app = yandex_app(pool.clone(), &direct_stub.uri());
    let cookie = register(&app, "registry-landings@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let root = format!("/api/projects/{project}");
    let base = format!("{root}/evaluation");
    let profile = call(
        &app,
        "PUT",
        &format!("{root}/profile"),
        c,
        Some(json!({"website":"https://shop.example/"})),
        Some("0"),
    )
    .await;
    assert_eq!(profile.status, StatusCode::OK, "{:?}", profile.body);
    let category = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Подарки"})),
        None,
    )
    .await;
    let product = call(
        &app, "POST", &format!("{root}/products"), c,
        Some(json!({"name":"Коза","continuum":"pure_product","primary_category_id":category.body["id"]})), None,
    ).await;
    let product = product.body["id"].as_str().unwrap();
    let product_key = format!("product:{product}");
    let r = call(
        &app,
        "PUT",
        &format!("{root}/marketing-system"),
        c,
        Some(json!({"platform":{
            "fixed":{"catalog":"/kollekcii","contacts":"https://shop.example/?utm_source=test"},
            "products":{product:"https://shop.example/simvol-2027-koza"}},
            "infra":[],"channels":[]})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let import = |account: &str, placement: &str, with_urls: bool| {
        let mut sheets = eval_direct_search("3000");
        let rows = sheets[0]["rows"].as_array_mut().unwrap();
        rows[0][0] = json!(if placement == "РСЯ" {
            "Отчёт: API Директа · РСЯ · Эффективность"
        } else {
            "Отчёт: Статистика по кампании · Размещение в поиске"
        });
        rows[1][0] = json!(format!("Клиент: Магазин ({account})"));
        rows[7][0] = json!(format!("Фильтры отчёта: Тип площадки = {placement}"));
        for row in &mut rows[9..11] {
            row[4] = json!(placement);
        }
        if with_urls {
            for (index, link) in [
                (8, "Landing URL"),
                (9, "https://shop.example/simvol-2027-koza?utm_source=yandex"),
                (10, "https://shop.example/kollekcii"),
                (11, ""),
            ] {
                rows[index].as_array_mut().unwrap().push(json!(link));
            }
        }
        sheets
    };
    let submit_for = |sheets: Value, tool: &'static str, product: Option<&str>| {
        let app = &app;
        let cookie = &cookie;
        let preview = format!("{base}/imports/preview");
        let imports = format!("{base}/imports");
        let entry = json!({"tool":tool,"product_id":product});
        let for_product = product.is_some();
        async move {
            let p = eval_post(
                app,
                cookie,
                &preview,
                json!({"file_name":"report.xlsx","sheets":sheets,"entry":entry}),
            )
            .await;
            let mut meta = p.body["report"]["meta"].clone();
            assert!(meta.is_object(), "{:?}", p.body);
            if for_product {
                meta["account_id"] = json!("coffee-shop");
                meta["currency"] = json!("RUB");
                meta["time_zone"] = json!("Europe/Moscow");
            }
            meta["confirmed"] = json!(true);
            eval_post(app, cookie, &imports,
                json!({"file_name":"report.xlsx","sheets":sheets,"entry":entry,"meta":meta,"mode":"skip"})).await
        }
    };
    let submit = |sheets, tool| submit_for(sheets, tool, None);
    for (account, placement, tool, urls) in [
        ("coffee-shop", "РСЯ", "yandex_rsya", true),
        ("coffee-shop", "Поиск", "yandex_search", false),
        ("other-cabinet", "РСЯ", "yandex_rsya", true),
    ] {
        let r = submit(import(account, placement, urls), tool).await;
        assert_eq!(r.body["outcome"]["kind"], "imported", "{:?}", r.body);
    }
    let data = call(&app, "GET", &format!("{base}/data"), c, None, None).await;
    let campaign = |account: &str| {
        data.body["registry"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["account_id"] == account)
            .unwrap()
    };
    let main = campaign("coffee-shop");
    let other = campaign("other-cabinet");
    assert_eq!(main["external_id"], other["external_id"]);
    assert_eq!(
        main["direct_placements"],
        json!(["yandex_search", "yandex_rsya"])
    );
    let path = |row: &Value, placement: &str| {
        format!(
            "{base}/registry/{}/landings?placement={placement}",
            row["id"].as_str().unwrap()
        )
    };
    let rsya = path(main, "yandex_rsya");
    let search = path(main, "yandex_search");
    let foreign = path(other, "yandex_rsya");
    let read = |url: String| {
        let app = &app;
        async move { call(app, "GET", &url, c, None, None).await }
    };
    let confirm = |url: String,
                   kind: &'static str,
                   entity: &'static str,
                   page: String,
                   checked: Option<&'static str>| {
        let app = &app;
        async move {
            call(
                app,
                "PUT",
                &url,
                c,
                Some(json!({"level":kind,"entity_id":entity,
            "page_key":page,"checked_url":checked})),
                None,
            )
            .await
        }
    };
    let view = read(rsya.clone()).await;
    assert_eq!(view.status, StatusCode::OK, "{:?}", view.body);
    assert_eq!(view.body["results"], json!([]));
    let homepage: Vec<_> = view.body["pages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|page| page["url"] == "https://shop.example/")
        .collect();
    assert_eq!(homepage.len(), 1);
    assert_eq!(homepage[0]["key"], "fixed:home");
    assert_eq!(homepage[0]["product_id"], Value::Null);

    let ad = |body: &Value| {
        body["targets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|target| target["id"] == "9001" && target["level"] == "ad")
            .unwrap()
            .clone()
    };
    assert_eq!(ad(&view.body)["suggested_page"], product_key);
    assert_eq!(ad(&view.body)["confirmed"], Value::Null);
    let ambiguous = confirm(rsya.clone(), "campaign", "", product_key.clone(), None).await;
    assert_eq!(ambiguous.status, StatusCode::UNPROCESSABLE_ENTITY);
    let wrong = confirm(rsya.clone(), "ad", "9001", "fixed:catalog".to_owned(), None).await;
    assert_eq!(wrong.status, StatusCode::UNPROCESSABLE_ENTITY);
    let accepted = confirm(rsya.clone(), "ad", "9001", product_key.clone(), None).await;
    assert_eq!(accepted.status, StatusCode::OK, "{:?}", accepted.body);
    assert_eq!(accepted.body["results"].as_array().unwrap().len(), 1);
    assert_eq!(accepted.body["results"][0]["spend"], "3000");
    assert_eq!(accepted.body["results"][0]["product_id"], product);
    assert_eq!(read(search.clone()).await.body["results"], json!([]));
    assert_eq!(read(foreign.clone()).await.body["results"], json!([]));
    assert_eq!(ad(&read(foreign).await.body)["confirmed"], Value::Null);
    let duplicate = submit(import("coffee-shop", "РСЯ", true), "yandex_rsya").await;
    assert_eq!(duplicate.body["outcome"]["kind"], "unchanged");
    assert_eq!(read(rsya).await.body["results"], accepted.body["results"]);

    // Without a report URL, explicit verification is required. Reassigning preserves earlier results.
    let rejected = confirm(search.clone(), "ad", "9001", product_key.clone(), None).await;
    assert_eq!(rejected.status, StatusCode::UNPROCESSABLE_ENTITY);
    let first = confirm(
        search.clone(),
        "ad",
        "9001",
        product_key.clone(),
        Some("https://shop.example/simvol-2027-koza"),
    )
    .await;
    assert_eq!(first.status, StatusCode::OK, "{:?}", first.body);
    // #137: the declared canonical URL of a live page is not proof of a Direct destination.
    let unverified_alias = confirm(
        search.clone(),
        "ad",
        "9001",
        "fixed:catalog".to_owned(),
        Some("https://shop.example/Kollekcii"),
    )
    .await;
    assert_eq!(unverified_alias.status, StatusCode::UNPROCESSABLE_ENTITY);
    let unchanged = read(search.clone()).await;
    assert_eq!(
        ad(&unchanged.body)["confirmed"],
        ad(&first.body)["confirmed"]
    );
    assert_eq!(unchanged.body["results"], first.body["results"]);

    let reassigned = confirm(
        search.clone(),
        "ad",
        "9001",
        "fixed:catalog".to_owned(),
        Some("https://shop.example/kollekcii"),
    )
    .await;
    assert_eq!(reassigned.status, StatusCode::OK, "{:?}", reassigned.body);
    assert!(ad(&reassigned.body)["confirmed"]["effective_from"].is_string());
    assert_eq!(reassigned.body["results"], first.body["results"]);

    let homepage_confirmation = confirm(
        search.clone(),
        "ad",
        "9002",
        "fixed:home".to_owned(),
        Some("https://shop.example/?utm_source=direct"),
    )
    .await;
    assert_eq!(
        homepage_confirmation.status,
        StatusCode::OK,
        "{:?}",
        homepage_confirmation.body
    );
    let homepage_ad = homepage_confirmation.body["targets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|target| target["id"] == "9002" && target["level"] == "ad")
        .unwrap();
    assert_eq!(
        homepage_ad["confirmed"]["page_url"],
        "https://shop.example/"
    );
    assert_eq!(
        ad(&homepage_confirmation.body)["confirmed"],
        ad(&reassigned.body)["confirmed"]
    );

    // #134: Gate 5 counts the same campaign once even with two qualifying placements.
    let forecast = format!("{root}/forecast/products/{product}");
    let direct = submit_for(
        json!([{"name":"rsya","rows":[
            ["ID кампании","Кампания","Дата","Показы","Клики","Расход","Конверсия по цели «Заявка»","product_id"],
            ["7123457","Кампания продукта","01.11.2026","1000","40","2000","2",product],
            ["7123457","Кампания продукта","02.11.2026","800","20","1000","1",product]
        ]}]),
        "yandex_rsya",
        Some(product),
    )
    .await;
    assert_eq!(
        direct.body["outcome"]["kind"], "imported",
        "{:?}",
        direct.body
    );

    // Make the Search reassignment effective immediately after the imported report.
    sqlx::query(
        "update evaluation_campaign_landings set effective_from = '2026-11-15'
          where campaign_id = $1 and placement = 'yandex_search' and entity_id = '9001'
            and effective_from is not null",
    )
    .bind(main["id"].as_str().unwrap().parse::<uuid::Uuid>().unwrap())
    .execute(&pool)
    .await
    .unwrap();
    let current = read(forecast.clone()).await;
    assert_eq!(current.body["inputs"]["campaigns"], 2);
    assert_eq!(
        current.body["inputs"]["product_campaigns"]["confirmed_page"][0]["placements"],
        json!(["yandex_rsya"])
    );

    let period = |key: &'static str, value: &'static str| {
        let url = format!("{forecast}/period");
        let app = &app;
        async move {
            call(
                app,
                "PUT",
                &url,
                c,
                Some(json!({"key":key,"value":value})),
                None,
            )
            .await
        }
    };
    let r = period("duration", "14").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = period("change", "2026-11-15").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let inputs = &r.body["inputs"];
    assert_eq!(inputs["campaigns"], 2);
    assert_eq!(inputs["budget"], Value::Null);
    let rows = &inputs["product_campaigns"];
    assert_eq!(rows["direct"].as_array().unwrap().len(), 1);
    assert_eq!(rows["direct"][0]["external_id"], "7123457");
    assert_eq!(rows["direct"][0]["placements"], json!(["yandex_rsya"]));
    assert_eq!(rows["confirmed_page"].as_array().unwrap().len(), 1);
    assert_eq!(rows["confirmed_page"][0]["id"], main["id"]);
    assert_eq!(rows["confirmed_page"][0]["account_id"], "coffee-shop");
    assert_eq!(
        rows["confirmed_page"][0]["placements"],
        json!(["yandex_rsya", "yandex_search"])
    );
    assert!(rows["confirmed_page"][0].get("spend").is_none());
    let r = period("change", "2026-12-01").await;
    assert_eq!(r.body["inputs"]["campaigns"], 1);
    assert_eq!(
        r.body["inputs"]["product_campaigns"]["confirmed_page"],
        json!([])
    );

    let another = call(
        &app, "POST", &format!("{root}/products"), c,
        Some(json!({"name":"Шапка Коза","continuum":"pure_product","primary_category_id":category.body["id"]})),
        None,
    ).await;
    let other_product = read(format!(
        "{root}/forecast/products/{}",
        another.body["id"].as_str().unwrap()
    ))
    .await;
    assert_eq!(other_product.body["inputs"]["campaigns"], 0);
    let company = read(format!("{root}/forecast/company")).await;
    assert_eq!(company.body["inputs"]["campaigns"], 3);
    assert!(company.body["inputs"].get("product_campaigns").is_none());

    // #64: the current state is from the last successful Passport check, while
    // the impressions must come from the selected page and placement.
    let search_status = format!("{root}/products/{product}/implementation/direct-status/search");
    let rsya_status = format!("{root}/products/{product}/implementation/direct-status/rsya");
    assert_eq!(
        read(rsya_status.clone()).await.body["status"],
        "account_unavailable"
    );
    let project_id = project.parse::<uuid::Uuid>().unwrap();
    let grant = uuid::Uuid::new_v4();
    let checked = "2026-12-13T10:00:00Z";
    sqlx::query(
        "insert into oauth_accounts
         (id, project_id, source, connected_by, client_id, account_id, scopes,
          access_token, refresh_token, expires_at, resource_id, resource_owner,
          resource_target, access, checked_at, resource_campaigns, direct_campaign_status)
         select $1, $2, 'direct', id, 'test-client', '7', 'direct:api',
                $4, $5, now() + interval '1 hour', '7', 'coffee-shop',
                'https://shop.example/', 'available', now(), array['7123456','7123457'], $3
         from users where email = 'registry-landings@example.com'",
    )
    .bind(grant)
    .bind(project_id)
    .bind(sqlx::types::Json(json!({
        "checked_at": checked,
        "currency": "RUB",
        "campaigns": [
            {
                "id":"7123456","name":"Общая","state":"SUSPENDED",
                "status":"ACCEPTED","kind":"UNIFIED_CAMPAIGN",
                "search_placements":{"search_results":true,"product_gallery":false},
                "strategies":{"network":{
                    "strategy":"PAY_FOR_CONVERSION",
                    "payment":"conversions",
                    "scope":"placement",
                    "limit":{
                        "amount":"1500","scope":"placement","adaptive":false,
                        "period":{"kind":"dates","start":"2026-12-07","end":"2026-12-20"}
                    }
                }}
            },
            {"id":"7123457","name":"Кампания продукта","state":"ON","status":"ACCEPTED","kind":"UNIFIED_CAMPAIGN"}
        ]
    })))
    .bind(TokenCipher::from_base64(YANDEX_KEY).unwrap().seal("direct-fixture", &aad(grant.as_bytes(), "access")))
    .bind(TokenCipher::from_base64(YANDEX_KEY).unwrap().seal("direct-refresh-fixture", &aad(grant.as_bytes(), "refresh")))
    .execute(&pool)
    .await
    .unwrap();
    // Passport receives only the explicitly attributable product rows and their exact report dates.
    for (key, value) in [("duration", "14"), ("change", "2026-10-31")] {
        let period = call(
            &app,
            "PUT",
            &format!("{root}/passport-metrics/period"),
            c,
            Some(json!({"scope":product,"key":key,"value":value})),
            None,
        )
        .await;
        assert_eq!(period.status, StatusCode::OK, "{:?}", period.body);
    }
    let passport = call(
        &app,
        "GET",
        &format!("{root}/passport-metrics"),
        c,
        None,
        None,
    )
    .await;
    let scoped = passport.body["scopes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["scope"] == product)
        .unwrap();
    let cost = scoped["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["metric"] == "cost")
        .unwrap();
    assert_eq!(cost["right"]["value"], 6000.0, "{scoped:?}");
    assert!(cost["left"].is_null());
    assert_eq!(
        cost["right"]["period"],
        json!({"start":"2026-11-01","end":"2026-11-14"})
    );
    let rsya_view = read(rsya_status.clone()).await;
    assert_eq!(rsya_view.status, StatusCode::OK, "{:?}", rsya_view.body);
    assert_eq!(rsya_view.body["status"], "available");
    assert!(rsya_view.body["gallery_target"].is_null());
    let saved_campaigns = rsya_view.body["campaigns"].as_array().unwrap();
    assert_eq!(saved_campaigns.len(), 2);
    let status_of = |id| saved_campaigns.iter().find(|row| row["id"] == id).unwrap();
    assert_eq!(status_of("7123456")["state"], "suspended");
    assert_eq!(status_of("7123456")["checked_at"], checked);
    assert_eq!(status_of("7123456")["stale"], false);
    assert_eq!(status_of("7123456")["strategy_currency"], "RUB");
    assert_eq!(status_of("7123456")["strategy"]["payment"], "conversions");
    assert_eq!(
        status_of("7123456")["strategy"]["limit"]["period"],
        json!({"kind":"dates","start":"2026-12-07","end":"2026-12-20"})
    );
    assert_eq!(
        status_of("7123456")["budget_comparison"],
        json!({"status":"unknown","reason":"approved_missing"})
    );
    assert_eq!(
        status_of("7123456")["impressions"],
        json!({"from":"2026-11-01","to":"2026-11-14"})
    );
    assert_eq!(status_of("7123457")["state"], "on");
    assert_eq!(status_of("7123457")["impressions"], Value::Null);
    assert_eq!(read(search_status).await.body["status"], "no_campaign");

    let segment = call(
        &app,
        "POST",
        &format!("{root}/segments"),
        c,
        Some(json!({"name":"Частные покупатели"})),
        None,
    )
    .await;
    let group = call(
        &app,
        "POST",
        &format!("{root}/implementation/company-rsya/groups"),
        c,
        Some(json!({"name":"Коллекции","segment_id":segment.body["id"],
            "page_key":"fixed:catalog","interests":"",
            "audience":{"include":"Посетители каталога","exclude":"Купили","autotargeting":false}})),
        None,
    )
    .await;
    assert_eq!(group.status, StatusCode::OK, "{:?}", group.body);
    let company_status = format!(
        "{root}/implementation/company-launch/rsya/{}/direct-status",
        group.body["groups"][0]["id"].as_str().unwrap()
    );
    assert_eq!(
        read(company_status.clone()).await.body["status"],
        "no_campaign"
    );
    let confirmed = confirm(
        path(main, "yandex_rsya"),
        "ad",
        "9002",
        "fixed:catalog".to_owned(),
        None,
    )
    .await;
    assert_eq!(confirmed.status, StatusCode::OK, "{:?}", confirmed.body);
    let company_status = read(company_status).await;
    assert_eq!(
        company_status.body["campaigns"].as_array().unwrap().len(),
        1
    );
    assert_eq!(company_status.body["campaigns"][0]["id"], "7123456");
    assert_eq!(
        company_status.body["campaigns"][0]["strategy"],
        *status_of("7123456").get("strategy").unwrap()
    );
    assert_eq!(
        company_status.body["campaigns"][0]["impressions"]["to"],
        "2026-11-14"
    );

    // #111: two observed ads can share a page, but the selected group and ad must match.
    let registry_id: uuid::Uuid = main["id"].as_str().unwrap().parse().unwrap();
    sqlx::query(
        "insert into evaluation_rows (project_id, import_id, campaign_id, record)
         select r.project_id, r.import_id, r.campaign_id,
                r.record || '{\"group_id\":\"553\",\"ad_id\":\"9003\"}'::jsonb
           from evaluation_rows r join evaluation_imports i on i.id = r.import_id
           where r.campaign_id = $1 and i.tool = 'yandex_rsya' and r.record ->> 'ad_id' = '9001'",
    )
    .bind(registry_id)
    .execute(&pool)
    .await
    .unwrap();
    let second = confirm(
        path(main, "yandex_rsya"),
        "ad",
        "9003",
        product_key.clone(),
        None,
    )
    .await;
    assert_eq!(second.status, StatusCode::OK, "{:?}", second.body);
    let local_group = uuid::Uuid::new_v4();
    sqlx::query(
        "insert into product_rsya_groups (id, project_id, product_id, jtbd_key, ads)
         values ($1, $2, $3, 'primary', $4)",
    )
    .bind(local_group)
    .bind(project_id)
    .bind(product.parse::<uuid::Uuid>().unwrap())
    .bind(sqlx::types::Json(
        json!([{"id":"local-1","headings":["Коза"],"texts":["Подарок"],"images":[]}]),
    ))
    .execute(&pool)
    .await
    .unwrap();
    let product_links =
        format!("{root}/implementation/direct-ad-links/rsya/{local_group}?product_id={product}");
    let choices = read(product_links.clone()).await;
    assert_eq!(choices.status, StatusCode::OK, "{:?}", choices.body);
    let candidates = choices.body["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2, "{:?}", choices.body);
    assert!(candidates.iter().all(|row| row["ad_id"] != "9002"));
    assert_eq!(choices.body["ads"][0]["linked"], Value::Null);
    let put_link = |url: String, local: &str, campaign: &Value, group: &str, ad: &str| {
        let body = json!({"local_ad":local,
            "selection":{"registry_id":campaign,"group_id":group,"ad_id":ad}});
        let app = &app;
        async move { call(app, "PUT", &url, c, Some(body), None).await }
    };
    for (campaign, group, ad) in [
        (&main["id"], "551", "9003"),
        (&main["id"], "552", "9002"),
        (&other["id"], "553", "9003"),
    ] {
        let rejected = put_link(product_links.clone(), "local-1", campaign, group, ad).await;
        assert_eq!(
            rejected.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{:?}",
            rejected.body
        );
    }
    for _ in 0..2 {
        let saved = put_link(product_links.clone(), "local-1", &main["id"], "553", "9003").await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
        assert_eq!(saved.body["ads"][0]["linked"]["ad_id"], "9003");
    }
    let returned = read(product_links.clone()).await;
    assert_eq!(returned.body["ads"][0]["linked"]["group_id"], "553");
    let count: i64 = sqlx::query_scalar("select count(*) from direct_ad_links where group_id = $1")
        .bind(local_group)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 1);
    let duplicate_group = uuid::Uuid::new_v4();
    sqlx::query(
        "insert into product_rsya_groups (id, project_id, product_id, jtbd_key, ads)
         select $1, project_id, product_id, jtbd_key, ads
           from product_rsya_groups where id = $2",
    )
    .bind(duplicate_group)
    .bind(local_group)
    .execute(&pool)
    .await
    .unwrap();
    let duplicate_url = format!(
        "{root}/implementation/direct-ad-links/rsya/{duplicate_group}?product_id={product}"
    );
    let duplicate = put_link(duplicate_url, "local-1", &main["id"], "553", "9003").await;
    assert_eq!(
        duplicate.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{:?}",
        duplicate.body
    );
    let wrong_placement = product_links.replace("/rsya/", "/search/");
    assert_eq!(read(wrong_placement).await.status, StatusCode::NOT_FOUND);

    Mock::given(method("POST"))
        .and(stub_path("/json/v501/ads"))
        .and(body_partial_json(json!({"params":{"SelectionCriteria":{"CampaignIds":[7123456]}}})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "result":{"Ads":[
                {"Id":9001,"CampaignId":7123456,"AdGroupId":551,
                 "TextAd":{"Title":"Other ad","Text":"Other text","Href":"https://shop.example/simvol-2027-koza"}},
                {"Id":9004,"CampaignId":7123456,"AdGroupId":554,
                 "ResponsiveAd":{"Titles":[{"Title":"Купить"},{"Title":"Коза"}],"Texts":[{"Text":"Подарок"}],
                    "Href":"https://shop.example/simvol-2027-koza"}},
                {"Id":9002,"CampaignId":7123456,"AdGroupId":552,
                 "TextAd":{"Title":"Коллекции","Text":"Сезонные подарки","Href":"https://shop.example/"}},
                {"Id":9003,"CampaignId":7123456,"AdGroupId":553,
                 "ResponsiveAd":{"Titles":[{"Title":"Коза"}],"Texts":[{"Text":"Подарок"}],
                    "Href":"https://shop.example/simvol-2027-koza?utm_source=yandex&utm_medium=cpc&utm_content={ad_id}&utm_term={source}"}}
            ]}
        })))
        .mount(&direct_stub)
        .await;
    let refresh = read(format!("{product_links}&from_direct=true")).await;
    assert_eq!(refresh.status, StatusCode::OK, "{:?}", refresh.body);
    let comparison = &refresh.body["ads"][0]["comparison"];
    assert_eq!(comparison["ad_id"], "9003");
    assert_eq!(comparison["state"], "current", "{:?}", refresh.body);
    let fields = comparison["fields"].as_array().unwrap();
    let field = |key| fields.iter().find(|row| row["field"] == key).unwrap();
    assert_eq!(field("title")["status"], "matches");
    assert_eq!(field("text")["status"], "matches");
    assert_eq!(field("destination")["status"], "matches");
    assert_eq!(field("parameters")["status"], "differs");
    assert_eq!(field("button")["status"], "unknown");
    let reread = read(product_links.clone()).await;
    assert_eq!(reread.body["ads"][0]["comparison"], *comparison);

    let company_group = group.body["groups"][0]["id"].as_str().unwrap();
    let company_launch = format!("{root}/implementation/company-launch/rsya/{company_group}");
    let prepared = call(&app, "PUT", &company_launch, c, Some(json!({
        "version":0,
        "settings":{"headline":"Коллекции","ad_text":"Сезонные подарки","strategy":"","budget":""}
    })), None).await;
    assert_eq!(prepared.status, StatusCode::OK, "{:?}", prepared.body);
    assert_eq!(prepared.body["rsya_segment"], "Частные покупатели");
    assert_eq!(
        prepared.body["rsya_audience"]["include"],
        "Посетители каталога"
    );
    assert_eq!(prepared.body["rsya_audience"]["exclude"], "Купили");
    assert_eq!(prepared.body["rsya_audience"]["autotargeting"], false);
    let company_links = format!("{root}/implementation/direct-ad-links/rsya/{company_group}");
    let available = read(company_links.clone()).await;
    assert_eq!(available.body["candidates"].as_array().unwrap().len(), 1);
    assert_eq!(available.body["candidates"][0]["ad_id"], "9002");
    let saved = put_link(company_links.clone(), "1", &main["id"], "552", "9002").await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    assert_eq!(
        read(company_links.clone()).await.body["ads"][0]["linked"]["ad_id"],
        "9002"
    );
    let compared = read(format!("{company_links}?from_direct=true")).await;
    let company = &compared.body["ads"][0]["comparison"];
    assert_eq!(company["ad_id"], "9002");
    assert_eq!(company["fields"][0]["status"], "matches");
    assert_eq!(company["fields"][2]["status"], "differs");
    assert_eq!(company["fields"][2]["direct"], "https://shop.example/");

    // #132: one observed search group retains its exact keywords and responsive variants.
    // Use a new ad. The reassigned ad above needs the next completed reporting day.
    sqlx::query(
        "insert into evaluation_rows (project_id, import_id, campaign_id, record)
         select r.project_id, r.import_id, r.campaign_id,
                r.record || '{\"group_id\":\"554\",\"ad_id\":\"9004\"}'::jsonb
           from evaluation_rows r join evaluation_imports i on i.id = r.import_id
           where r.campaign_id = $1 and i.tool = 'yandex_search' and r.record ->> 'ad_id' = '9001'",
    )
    .bind(registry_id)
    .execute(&pool)
    .await
    .unwrap();
    let search_confirmed = confirm(
        path(main, "yandex_search"),
        "ad",
        "9004",
        product_key.clone(),
        Some("https://shop.example/simvol-2027-koza"),
    )
    .await;
    assert_eq!(
        search_confirmed.status,
        StatusCode::OK,
        "{:?}",
        search_confirmed.body
    );
    let search_group = uuid::Uuid::new_v4();
    sqlx::query(
        "insert into product_search_groups (id, project_id, product_id, jtbd_key, phrases, ads)
           values ($1, $2, $3, 'primary', array['draft-phrase'], $4)",
    )
    .bind(search_group)
    .bind(project_id)
    .bind(product.parse::<uuid::Uuid>().unwrap())
    .bind(sqlx::types::Json(
        json!([{"title":"Коза","extra_title":"","text":"Подарок"}]),
    ))
    .execute(&pool)
    .await
    .unwrap();
    let search_links =
        format!("{root}/implementation/direct-ad-links/search/{search_group}?product_id={product}");
    let link = put_link(search_links.clone(), "1", &main["id"], "554", "9004").await;
    assert_eq!(link.status, StatusCode::OK, "{:?}", link.body);
    assert!(read(search_links.clone()).await.body["search_groups"][0]["facts"].is_null());

    for (service, selection, result) in [
        (
            "adgroups",
            json!({"Ids":[554]}),
            json!({"AdGroups":[
                {"Id":554,"CampaignId":7123456,"Name":"Коза","NegativeKeywords":null}
            ]}),
        ),
        (
            "campaigns",
            json!({"Ids":[7123456]}),
            json!({"Campaigns":[
                {"Id":7123456,"NegativeKeywords":{"Items":["бесплатно"]}}
            ]}),
        ),
        (
            "keywords",
            json!({"AdGroupIds":[554]}),
            json!({"Keywords": (1..=10).map(|id| json!({
            "Id":id, "CampaignId":7123456, "AdGroupId":554,
            "Keyword":format!("!коза +на заказ {id}"),"State":"ON","Status":"ACCEPTED"
        })).collect::<Vec<_>>()}),
        ),
        (
            "ads",
            json!({"AdGroupIds":[554]}),
            json!({"Ads":[
                {"Id":9004,"CampaignId":7123456,"AdGroupId":554,"State":"ON","Status":"ACCEPTED",
                 "Type":"RESPONSIVE_AD","ResponsiveAd":{
                    "Href":"https://shop.example/simvol-2027-koza?utm_source=direct",
                    "AdImages":{"Items":[{"ImageHash":"goat-image","Status":"ACCEPTED"}]},
                    "PriceExtension":null,
                    "Titles":[{"Title":"Купить"},{"Title":"Коза"},{"Title":"Мастерская"},{"Title":"Новый год"},{"Title":"Сувенир"}],
                    "Texts":[{"Text":"Сезонный товар"},{"Text":"Подарок"}],
                    "SitelinkSetId":20,"AdExtensions":[
                        {"AdExtensionId":31,"Type":"CALLOUT"},
                        {"AdExtensionId":32,"Type":"CALLOUT"},
                        {"AdExtensionId":33,"Type":"CALLOUT"}
                    ]
                 }}
            ]}),
        ),
        (
            "sitelinks",
            json!({"Ids":[20]}),
            json!({"SitelinksSets":[
                {"Id":20,"Sitelinks":(1..=4).map(|n| json!({
                    "Title":format!("Раздел {n}"),"Href":format!("https://shop.example/section-{n}")
                })).collect::<Vec<_>>()}
            ]}),
        ),
        (
            "adextensions",
            json!({"Ids":[31,32,33]}),
            json!({"AdExtensions":[
                {"Id":31,"Callout":{"CalloutText":"Сделано вручную"}},
                {"Id":32,"Callout":{"CalloutText":"В наличии"}},
                {"Id":33,"Callout":{"CalloutText":"Доставка"}}
            ]}),
        ),
    ] {
        Mock::given(method("POST"))
            .and(stub_path(format!("/json/v501/{service}")))
            .and(body_partial_json(
                json!({"params":{"SelectionCriteria":selection}}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"result":result})))
            .expect(1)
            .mount(&direct_stub)
            .await;
    }
    let search_refresh = read(format!("{search_links}&from_direct=true")).await;
    assert_eq!(
        search_refresh.status,
        StatusCode::OK,
        "{:?}",
        search_refresh.body
    );
    let group_fact = &search_refresh.body["search_groups"][0];
    let actual = &group_fact["facts"];
    assert_eq!(actual["group_id"], "554");
    assert_eq!(actual["keywords"].as_array().unwrap().len(), 10);
    assert_eq!(actual["keywords"][0]["text"], "!коза +на заказ 1");
    assert_eq!(actual["group_negatives"], json!([]));
    assert_eq!(actual["campaign_negatives"], json!(["бесплатно"]));
    assert_eq!(actual["ads"].as_array().unwrap().len(), 1);
    assert_eq!(actual["ads"][0]["titles"].as_array().unwrap().len(), 5);
    assert_eq!(actual["ads"][0]["texts"].as_array().unwrap().len(), 2);
    assert_eq!(actual["ads"][0]["callouts"].as_array().unwrap().len(), 3);
    assert_eq!(actual["ads"][0]["sitelinks"].as_array().unwrap().len(), 4);
    let gallery = &actual["ads"][0]["gallery"];
    assert_eq!(group_fact["gallery_target"], "product");
    assert_eq!(gallery["image"], true);
    assert_eq!(gallery["price"], false);
    assert_eq!(gallery["href_matches"], true);
    let status = read(format!(
        "{root}/products/{product}/implementation/direct-status/search"
    ))
    .await;
    assert_eq!(status.body["gallery_target"], "product");
    let placements = status.body["campaigns"]
        .as_array()
        .unwrap()
        .iter()
        .find(|campaign| campaign["id"] == "7123456")
        .unwrap();
    assert_eq!(placements["search_placements"]["search_results"], true);
    assert_eq!(placements["search_placements"]["product_gallery"], false);
    let compared = &search_refresh.body["ads"][0]["comparison"]["fields"];
    assert_eq!(compared[0]["status"], "matches");
    assert_eq!(compared[1]["status"], "matches");
    assert_eq!(
        read(search_links.clone()).await.body["search_groups"][0],
        *group_fact
    );
    let draft: (bool, String, Vec<String>, String) = sqlx::query_as(
        "select fixed, minus, phrases, ads->0->>'title' from product_search_groups where id = $1",
    )
    .bind(search_group)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        draft,
        (
            false,
            String::new(),
            vec!["draft-phrase".into()],
            "Коза".into()
        )
    );

    direct_stub.reset().await;
    Mock::given(method("POST"))
        .and(stub_path("/json/v501/ads"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&direct_stub)
        .await;
    let failed = read(format!("{product_links}&from_direct=true")).await;
    assert_eq!(failed.body["ads"][0]["comparison"]["state"], "unavailable");
    assert_eq!(
        failed.body["ads"][0]["comparison"]["fields"][0]["status"],
        "unknown"
    );
    let stale_group = read(format!("{search_links}&from_direct=true")).await;
    assert_eq!(stale_group.body["search_groups"][0]["refresh_failed"], true);
    assert_eq!(stale_group.body["search_groups"][0]["facts"], *actual);

    // The value consumed by the product gallery UI must come from the offer evidence in this saved snapshot.
    for (offer, catalog) in [(false, true), (true, false)] {
        let gallery = json!({
            "generate_offers":true,"generate_catalogs":true,
            "offer_filter_configured":offer,"catalog_filter_configured":catalog
        });
        sqlx::query(
            "update direct_search_group_observations
                set snapshot = jsonb_set(snapshot, '{ads,0,gallery}', $1)
              where project_id = $2 and group_id = $3",
        )
        .bind(sqlx::types::Json(gallery))
        .bind(project_id)
        .bind(search_group)
        .execute(&pool)
        .await
        .unwrap();
        let result = read(search_links.clone()).await;
        let result_group = &result.body["search_groups"][0];
        assert_eq!(result_group["gallery_target"], "product");
        let gallery = &result_group["facts"]["ads"][0]["gallery"];
        assert_eq!(gallery["filter_configured"], offer);
        assert_eq!(gallery["catalog_filter_configured"], catalog);
    }

    let failed_reread = read(product_links.clone()).await;
    assert_eq!(
        failed_reread.body["ads"][0]["comparison"],
        failed.body["ads"][0]["comparison"]
    );

    let moved = call(
        &app, "PUT", &format!("{root}/implementation/company-rsya/groups/{company_group}"),
        c, Some(json!({
            "version":group.body["groups"][0]["version"],
            "name":"Коллекции","segment_id":segment.body["id"],"page_key":"fixed:home","interests":""
        })), None,
    ).await;
    assert_eq!(moved.status, StatusCode::OK, "{:?}", moved.body);
    let moved_link = read(company_links).await;
    assert_eq!(moved_link.body["ads"][0]["linked"], Value::Null);
    assert_eq!(moved_link.body["ads"][0]["outdated"], true);

    guru_db::oauth_accounts::note_check(&pool, grant, None, Some("api_unavailable"))
        .await
        .unwrap();
    let stale = read(rsya_status).await;
    assert!(
        stale.body["campaigns"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| {
                row["stale"] == true
                    && row["checked_at"] == checked
                    && row["budget_comparison"]["reason"] == "stale"
            })
    );

    let outsider = register(&app, "registry-outsider@example.com").await;
    let forbidden = call(&app, "GET", &search, Some(&outsider), None, None).await;
    assert_eq!(forbidden.status, StatusCode::NOT_FOUND);
}

/// «Import pipeline» · preview → confirmed import → unchanged re-import → update with history → «Ошибка импорта».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_import_pipeline_report(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "eval-import@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}/evaluation");
    let preview_uri = format!("{base}/imports/preview");
    let commit_uri = format!("{base}/imports");
    let entry = json!({"tool": "yandex_search", "product_id": null});

    let preview = eval_post(
        &app,
        &cookie,
        &preview_uri,
        json!({"file_name": "search.xlsx", "sheets": eval_direct_search("3 000,50"), "entry": entry}),
    )
    .await;
    assert_eq!(preview.status, StatusCode::OK, "{:?}", preview.body);
    let report = &preview.body["report"];
    assert_eq!(report["meta"]["account_id"], "coffee-shop");
    assert_eq!(report["meta"]["currency"], "RUB");
    assert_eq!(report["rows"], 2);
    assert_eq!(report["duplicates"], 0);
    assert_eq!(report["issues"], json!([{"kind": "not_confirmed"}]));

    let mut meta = report["meta"].clone();
    meta["confirmed"] = json!(true);
    let body = |spend: &str, mode: &str| {
        json!({"file_name": "search.xlsx", "sheets": eval_direct_search(spend), "entry": entry,
               "meta": meta, "mode": mode})
    };
    let first = eval_post(&app, &cookie, &commit_uri, body("3 000,50", "skip")).await;
    assert_eq!(first.status, StatusCode::OK, "{:?}", first.body);
    assert_eq!(first.body["outcome"], json!({"kind": "imported"}));
    assert_eq!(first.body["campaigns"], 1);

    let again = eval_post(&app, &cookie, &commit_uri, body("3 000,50", "skip")).await;
    assert_eq!(again.body["outcome"], json!({"kind": "unchanged"}));
    let skipped = eval_post(&app, &cookie, &commit_uri, body("2 000", "skip")).await;
    assert_eq!(skipped.body["outcome"], json!({"kind": "skipped"}));
    assert_eq!(skipped.body["import_id"], Value::Null);
    let updated = eval_post(&app, &cookie, &commit_uri, body("2 000", "update")).await;
    assert_eq!(
        updated.body["outcome"]["kind"], "updated",
        "{:?}",
        updated.body
    );

    let bad = eval_post(
        &app,
        &cookie,
        &commit_uri,
        json!({"file_name": "notes.csv", "sheets": [{"name": "A", "rows": [["Заметка"], ["текст"]]}]}),
    )
    .await;
    assert_eq!(
        bad.body["failure"]["parse"]["kind"], "no_headers",
        "{:?}",
        bad.body
    );

    let data = call(&app, "GET", &format!("{base}/data"), c, None, None).await;
    assert_eq!(data.status, StatusCode::OK, "{:?}", data.body);
    let statuses: Vec<&str> = data.body["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["status"].as_str().unwrap())
        .collect();
    assert_eq!(statuses, ["failed", "updated", "unchanged", "superseded"]);
    assert_eq!(data.body["registry"][0]["external_id"], "7123456");
    assert_eq!(data.body["registry"][0]["name"], "Кофе зерно");
    let snapshots = data.body["input"]["snapshots"].as_array().unwrap();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0]["spend"], "3500");
    assert_eq!(data.body["ad_rows"][0]["status"], "ready");
    assert_eq!(data.body["finance"]["spend"], "3500");
    let tools = call(&app, "GET", &format!("{base}/tools"), c, None, None).await;
    let blocks = &tools.body["company"]["blocks"];
    assert_eq!(blocks[0]["status"], "ready");
    assert_eq!(blocks[2]["status"], "ready");

    let other = register(&app, "eval-import-other@example.com").await;
    let foreign = call(
        &app,
        "GET",
        &format!("{base}/data"),
        Some(other.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(foreign.status, StatusCode::NOT_FOUND);
    let foreign = eval_post(&app, &other, &commit_uri, body("3 000,50", "skip")).await;
    assert_eq!(foreign.status, StatusCode::NOT_FOUND);
}

/// «Import pipeline» · the tool entry: a Метрика CSV completes from the card; the product scope needs a real product.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_import_metrika_and_validation(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "eval-metrika@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}/evaluation");
    let commit_uri = format!("{base}/imports");
    let sheets = json!([{"name": "metrika", "rows": [
        ["Яндекс Метрика · Посещаемость"],
        ["ID кампании", "Дата", "Визиты", "Конверсия по цели «Заявка»"],
        ["counter-1", "01.11.2026", "120", "4"],
        ["counter-1", "02.11.2026", "100", "1"]
    ]}]);
    let entry = json!({"tool": "yandex_metrika"});
    let preview = eval_post(
        &app,
        &cookie,
        &format!("{base}/imports/preview"),
        json!({"file_name": "metrika.csv", "sheets": sheets, "entry": entry}),
    )
    .await;
    let report = &preview.body["report"];
    assert_eq!(
        report["meta"]["tool"], "yandex_metrika",
        "{:?}",
        preview.body
    );
    let kinds: Vec<&str> = report["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["kind"].as_str().unwrap())
        .collect();
    assert!(kinds.contains(&"account_required"), "{kinds:?}");
    assert!(kinds.contains(&"not_confirmed"), "{kinds:?}");

    let mut meta = report["meta"].clone();
    meta["account_id"] = json!("12345");
    meta["currency"] = json!("RUB");
    meta["time_zone"] = json!("Europe/Moscow");
    meta["confirmed"] = json!(true);
    let mut foreign_product = meta.clone();
    foreign_product["scope"] = json!("product");
    foreign_product["product_id"] = json!(uuid::Uuid::now_v7().to_string());
    let refused = eval_post(
        &app,
        &cookie,
        &commit_uri,
        json!({"file_name": "metrika.csv", "sheets": sheets, "entry": entry, "meta": foreign_product}),
    )
    .await;
    assert_eq!(
        refused.body["failure"]["commit"]["kind"], "issues",
        "{:?}",
        refused.body
    );

    let done = eval_post(
        &app,
        &cookie,
        &commit_uri,
        json!({"file_name": "metrika.csv", "sheets": sheets, "entry": entry, "meta": meta}),
    )
    .await;
    assert_eq!(
        done.body["outcome"],
        json!({"kind": "imported"}),
        "{:?}",
        done.body
    );
    let data = call(&app, "GET", &format!("{base}/data"), c, None, None).await;
    let metrika = data.body["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["tool"] == "yandex_metrika")
        .unwrap()
        .clone();
    assert_eq!(metrika["loaded"], true);
    assert_eq!(
        metrika["observations"][0]["metrics"]["conversions"], "5",
        "{metrika:?}"
    );
    let tools = call(&app, "GET", &format!("{base}/tools"), c, None, None).await;
    let separate = &tools.body["company"]["separate"];
    assert_eq!(
        separate[0],
        json!({"tool": "yandex_metrika", "status": "loaded"})
    );
}

/// «Yandex Direct «Search» workspace»: «Загрузить XLSX» checks the template, saves the analysis and fills the panel.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_import_search_workspace(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "eval-search@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}/evaluation");
    let preview_uri = format!("{base}/imports/preview");
    let commit_uri = format!("{base}/imports");
    let csv = eval_post(
        &app,
        &cookie,
        &preview_uri,
        json!({"file_name": "s.csv", "sheets": eval_direct_search("1"), "search_kind": "search"}),
    )
    .await;
    assert_eq!(csv.body["failure"]["search"]["kind"], "not_xlsx");
    let wrong = eval_post(
        &app,
        &cookie,
        &preview_uri,
        json!({"file_name": "s.xlsx", "sheets": eval_direct_search("1"), "search_kind": "queries"}),
    )
    .await;
    assert_eq!(
        wrong.body["failure"]["search"],
        json!({"kind": "wrong_panel", "panel": "search"})
    );

    let body = json!({"file_name": "s.xlsx", "sheets": eval_direct_search("3 000,50"), "search_kind": "search"});
    let preview = eval_post(&app, &cookie, &preview_uri, body.clone()).await;
    assert_eq!(
        preview.body["report"]["search_proof"], "xlsx",
        "{:?}",
        preview.body
    );
    assert_eq!(preview.body["report"]["issues"], json!([]));
    let saved = eval_post(&app, &cookie, &commit_uri, body.clone()).await;
    assert_eq!(
        saved.body["outcome"],
        json!({"kind": "imported"}),
        "{:?}",
        saved.body
    );
    let dup = eval_post(&app, &cookie, &commit_uri, body).await;
    assert_eq!(dup.body["outcome"], json!({"kind": "unchanged"}));

    let data = call(&app, "GET", &format!("{base}/data"), c, None, None).await;
    let panel = &data.body["search"][1];
    assert_eq!(panel["kind"], "search");
    let current = &panel["current"];
    assert_eq!(current["import"]["campaign_id"], "7123456", "{panel:?}");
    assert_eq!(current["levels"][0]["metrics"]["spend"], "4500.5");
    assert_eq!(current["levels"][0]["total_used"], true);
    assert_eq!(current["levels"].as_array().unwrap().len(), 3);
    assert_eq!(current["levels"][0]["trend_reason"], "no_previous");
    assert_eq!(current["rows"].as_array().unwrap().len(), 2);
    assert_eq!(data.body["search"][0]["current"], Value::Null);
    // A Search analysis is company level: it is not a period snapshot of the nine blocks.
    assert_eq!(data.body["input"]["snapshots"], json!([]));
    assert_eq!(data.body["registry"][0]["external_id"], "7123456");
}

/// «Nine blocks» 1 and 6: a Direct structure («Тексты») fills the setup and the change journal; delete restores.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_import_structure_and_delete(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "eval-structure@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}/evaluation");
    let commit_uri = format!("{base}/imports");
    let texts = |title: &str| {
        json!([{"name": "Тексты", "rows": [
            ["Тип кампании:", "Текстово-графические объявления"],
            ["№ заказа:", "7123456"],
            ["Валюта:", "RUB"],
            ["Название кампании", "ID группы", "Название группы", "ID фразы", "Фраза (с минус-словами)", "ID объявления", "Заголовок 1", "Текст", "Ссылка", "Регион"],
            ["Кофе зерно", "551", "Арабика", "1", "купить кофе", "9001", title, "Свежая обжарка", "https://coffee.test/", "213"],
            ["Кофе зерно", "552", "Робуста", "3", "робуста", "9002", "Робуста", "Крепко", "https://coffee.test/r", "213"]
        ]}])
    };
    let rsya = json!({"tool": "yandex_rsya"});
    let wrong = eval_post(
        &app,
        &cookie,
        &commit_uri,
        json!({"file_name": "c.xlsx", "sheets": texts("Кофе"), "entry": {"tool": "vk_ads"}}),
    )
    .await;
    assert_eq!(
        wrong.body["failure"]["structure_wrong_tool"], true,
        "{:?}",
        wrong.body
    );

    let preview = eval_post(
        &app,
        &cookie,
        &format!("{base}/imports/preview"),
        json!({"file_name": "c.xlsx", "sheets": texts("Кофе"), "entry": rsya}),
    )
    .await;
    assert_eq!(
        preview.body["structure"]["campaign"]["id"], "7123456",
        "{:?}",
        preview.body
    );
    assert_eq!(preview.body["structure"]["counts"]["groups"], 2);
    let body = |title: &str| json!({"file_name": "c.xlsx", "sheets": texts(title), "entry": rsya});
    let first = eval_post(&app, &cookie, &commit_uri, body("Кофе")).await;
    assert_eq!(
        first.body["structure"],
        json!({"unchanged": false, "changes": 1}),
        "{:?}",
        first.body
    );
    let same = eval_post(&app, &cookie, &commit_uri, body("Кофе")).await;
    assert_eq!(
        same.body["structure"],
        json!({"unchanged": true, "changes": 0})
    );
    let changed = eval_post(&app, &cookie, &commit_uri, body("Свежий кофе")).await;
    assert_eq!(
        changed.body["structure"],
        json!({"unchanged": false, "changes": 1})
    );

    let data = call(&app, "GET", &format!("{base}/data"), c, None, None).await;
    assert_eq!(data.body["setup"]["groups"], 2);
    assert_eq!(data.body["setup"]["rows"][0]["title"], "Свежий кофе");
    assert_eq!(data.body["registry"][0]["name"], "Кофе зерно");
    let journal = data.body["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 5, "{journal:?}");
    assert_eq!(
        journal
            .iter()
            .filter(|j| j["change"] == "title_changed")
            .count(),
        1
    );
    let tools = call(&app, "GET", &format!("{base}/tools"), c, None, None).await;
    assert_eq!(tools.body["company"]["blocks"][1]["status"], "ready");

    let latest = changed.body["import_id"].as_str().unwrap();
    let del = call(
        &app,
        "DELETE",
        &format!("{base}/imports/{latest}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(del.status, StatusCode::NO_CONTENT);
    let again = call(
        &app,
        "DELETE",
        &format!("{base}/imports/{latest}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
    let data = call(&app, "GET", &format!("{base}/data"), c, None, None).await;
    assert_eq!(data.body["setup"]["rows"][0]["title"], "Кофе");
    assert_eq!(data.body["journal"].as_array().unwrap().len(), 5);
}

// ---------- Account roles (docs/TECH.md «Roles») ----------

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn account_roles_admin_sees_every_project(pool: PgPool) {
    let app = app(pool.clone(), true);
    let owner = register(&app, "owner@example.com").await;
    let pid = new_project(&app, &owner).await;
    let stranger = register(&app, "user@example.com").await;
    let boss = register(&app, "admin@example.com").await;

    // A new account is a `user`: it sees only its own projects.
    let me = call(&app, "GET", "/api/auth/me", Some(boss.as_str()), None, None).await;
    assert_eq!(me.body["role"], "user");
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{pid}"),
        Some(stranger.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "GET",
        "/api/projects",
        Some(stranger.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(r.body.as_array().unwrap().len(), 0);

    // An admin sees, opens and edits every project.
    assert!(
        guru_db::users::set_role(&pool, "ADMIN@example.com", "admin")
            .await
            .unwrap()
    );
    let me = call(&app, "GET", "/api/auth/me", Some(boss.as_str()), None, None).await;
    assert_eq!(me.body["role"], "admin");
    let r = call(
        &app,
        "GET",
        "/api/projects",
        Some(boss.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(r.body.as_array().unwrap().len(), 1);
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{pid}"),
        Some(boss.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{pid}/profile"),
        Some(boss.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    // Back to `user`: access is gone; an unknown email changes nothing.
    assert!(
        guru_db::users::set_role(&pool, "admin@example.com", "user")
            .await
            .unwrap()
    );
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{pid}"),
        Some(boss.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert!(
        !guru_db::users::set_role(&pool, "nobody@example.com", "admin")
            .await
            .unwrap()
    );
}

/// «Plan, fact and deviation» · a product's Direct import, the Gate 3 «Мастер кампаний» card as its plan line, the
/// confirmed link and the reason the plan column stays empty; the Gate 4 sidebar counts the product's blocks.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_plan_fact_deviation_links(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "eval-plan@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let base = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(json!({"name": "Арабика"})),
        None,
    )
    .await;
    let product = r.body["id"].as_str().unwrap().to_owned();
    for (field, value) in [
        ("campaign_name", "Мастер · Арабика"),
        ("launch_status", "ready"),
        ("budget", "30 000"),
    ] {
        let r = call(
            &app,
            "PUT",
            &format!("{base}/products/{product}/implementation/master/field"),
            c,
            Some(json!({"field": field, "value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{field}: {:?}", r.body);
    }

    let eval = format!("{base}/evaluation");
    let entry = json!({"tool": "yandex_rsya", "product_id": product});
    let sheets = json!([{"name": "rsya", "rows": [
        ["ID кампании", "Дата", "Показы", "Клики", "Расход", "Конверсия по цели «Заявка»", "product_id"],
        ["7200001", "01.11.2026", "1000", "40", "2000", "2", product],
        ["7200001", "02.11.2026", "800", "20", "1000", "1", product]
    ]}]);
    let preview = eval_post(
        &app,
        &cookie,
        &format!("{eval}/imports/preview"),
        json!({"file_name": "rsya.csv", "sheets": sheets, "entry": entry}),
    )
    .await;
    assert_eq!(preview.status, StatusCode::OK, "{:?}", preview.body);
    let mut meta = preview.body["report"]["meta"].clone();
    meta["account_id"] = json!("rsya-1");
    meta["currency"] = json!("RUB");
    meta["time_zone"] = json!("Europe/Moscow");
    meta["confirmed"] = json!(true);
    let saved = eval_post(
        &app,
        &cookie,
        &format!("{eval}/imports"),
        json!({"file_name": "rsya.csv", "sheets": sheets, "entry": entry, "meta": meta}),
    )
    .await;
    assert_eq!(
        saved.body["outcome"],
        json!({"kind": "imported"}),
        "{:?} {:?}",
        saved.body,
        preview.body["report"]
    );

    let data_uri = format!("{eval}/data?product_id={product}");
    let data = call(&app, "GET", &data_uri, c, None, None).await;
    assert_eq!(data.status, StatusCode::OK, "{:?}", data.body);
    let plans = data.body["plans"].as_array().unwrap();
    assert_eq!(plans.len(), 1, "{plans:?}");
    let key = format!("master:{product}");
    assert_eq!(plans[0]["key"], key.as_str());
    assert_eq!(plans[0]["tool"], "yandex_rsya");
    assert_eq!(plans[0]["campaign_name"], "Мастер · Арабика");
    let observation = |body: &Value| {
        body["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["tool"] == "yandex_rsya")
            .unwrap()["observations"][0]
            .clone()
    };
    let o = observation(&data.body);
    assert_eq!(o["plan_reason"], "no_link", "{o:?}");
    assert_eq!(o["product_id"], product.as_str());
    let spend = o["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["metric"] == "spend")
        .unwrap()
        .clone();
    assert_eq!(spend["plan"], Value::Null);
    assert_eq!(spend["absolute"], Value::Null);
    let campaign = o["campaign_id"].as_str().unwrap().to_owned();

    let link_uri = format!("{eval}/plan-links");
    let link =
        |plan: Value| json!({"campaign_id": campaign, "tool": "yandex_rsya", "plan_key": plan});
    let r = call(
        &app,
        "PUT",
        &link_uri,
        c,
        Some(link(json!("vk_target:x"))),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = call(&app, "PUT", &link_uri, c, Some(link(json!(key))), None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    let data = call(&app, "GET", &data_uri, c, None, None).await;
    let o = observation(&data.body);
    assert_eq!(o["plan_key"], key.as_str());
    // No approved comparable plan (the Gate 3 plan approval is not ported) → «не совпадают».
    assert_eq!(o["plan_reason"], "mismatch", "{o:?}");
    let r = call(&app, "PUT", &link_uri, c, Some(link(Value::Null)), None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);

    // Gate 4 in the sidebar: the selected product's blocks.
    let r = call(
        &app,
        "PUT",
        &format!("{base}/product-selection"),
        c,
        Some(json!({"category_id": null, "uncategorized": true, "product_id": product})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &format!("{base}/sidebar"), c, None, None).await;
    let gate4 = &r.body[4];
    assert_eq!(gate4["slug"], "evaluation");
    assert_eq!(gate4["blocks"], 6);
    let started = gate4["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["status"] != "not_started")
        .count();
    assert!(started > 0, "{gate4:?}");

    let other = register(&app, "eval-plan-other@example.com").await;
    let r = call(
        &app,
        "PUT",
        &link_uri,
        Some(other.as_str()),
        Some(link(json!(key))),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// «Change journal» · «Добавить изменение»: create, validate, edit and delete a recorded change; it joins the import
/// events in «6. Журнал изменений».
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_change_journal_iterations(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "eval-journal@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let eval = format!("/api/projects/{project}/evaluation");
    let uri = format!("{eval}/iterations");
    let body = |after: &str, check: Value| {
        json!({"product_id": null, "campaign_id": null, "change_date": "2026-11-15", "level": "bid",
               "before": "30 ₽", "after": after, "reason": "CPA выше цели", "hypothesis": "снизить CPA",
               "target_metric": "cpa", "check_date": check, "status": "applied", "outcome": ""})
    };
    let r = call(&app, "POST", &uri, c, Some(body("", Value::Null)), None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = call(
        &app,
        "POST",
        &uri,
        c,
        Some(body("25 ₽", json!("2026-11-01"))),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    let r = call(
        &app,
        "POST",
        &uri,
        c,
        Some(body("25 ₽", json!("2026-11-29"))),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let id = r.body["id"].as_str().unwrap().to_owned();
    assert_eq!(r.body["level"], "bid");

    let data = call(&app, "GET", &format!("{eval}/data"), c, None, None).await;
    let journal = data.body["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 1, "{journal:?}");
    assert_eq!(journal[0]["after"], "25 ₽");
    assert_eq!(journal[0]["iteration"]["target_metric"], "cpa");
    assert_eq!(journal[0]["iteration"]["check_date"], "2026-11-29");
    assert_eq!(
        data.body["iteration_comparisons"][0]["reason"],
        "no_campaign"
    );

    let mut edited = body("20 ₽", json!("2026-11-29"));
    edited["status"] = json!("worked");
    edited["outcome"] = json!("CPA −12%");
    let item = format!("{uri}/{id}");
    let r = call(&app, "PUT", &item, c, Some(edited.clone()), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["status"], "worked");

    let other = register(&app, "eval-journal-other@example.com").await;
    let o = Some(other.as_str());
    let r = call(&app, "PUT", &item, o, Some(edited), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "DELETE", &item, o, None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    let r = call(&app, "DELETE", &item, c, None, None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let data = call(&app, "GET", &format!("{eval}/data"), c, None, None).await;
    assert_eq!(data.body["journal"], json!([]));
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_change_compares_the_verified_page_around_the_recorded_date(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "change-comparison@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let root = format!("/api/projects/{project}");
    let eval = format!("{root}/evaluation");
    let page = "https://shop.example/collections";
    let config = call(
        &app,
        "PUT",
        &format!("{root}/marketing-system"),
        c,
        Some(json!({"platform":{"fixed":{"catalog":page}},"infra":[],"channels":[]})),
        Some("0"),
    )
    .await;
    assert_eq!(config.status, StatusCode::OK, "{:?}", config.body);
    let period = call(
        &app,
        "PUT",
        &format!("{root}/passport-metrics/period"),
        c,
        Some(json!({"scope":"","key":"duration","value":"7"})),
        None,
    )
    .await;
    assert_eq!(period.status, StatusCode::OK, "{:?}", period.body);

    let import = |range: &'static str, spend: &'static str, goal: &'static str| {
        let app = &app;
        let cookie = &cookie;
        let eval = &eval;
        async move {
            let mut sheets = eval_direct_search(spend);
            let rows = sheets[0]["rows"].as_array_mut().unwrap();
            rows[0][0] = json!("Отчёт: API Директа · РСЯ · Эффективность");
            rows[2][0] = json!(format!("Период: {range}"));
            rows[5][0] = json!(format!("Цель: {goal}"));
            rows[7][0] = json!("Фильтры отчёта: Тип площадки = РСЯ");
            rows[9][4] = json!("РСЯ");
            rows[10][2] = json!("551");
            rows[10][4] = json!("РСЯ");
            rows[10][8] = json!("300");
            rows.pop();
            let entry = json!({"tool":"yandex_rsya","product_id":null});
            let preview = eval_post(
                app,
                cookie,
                &format!("{eval}/imports/preview"),
                json!({"file_name":"rsya.xlsx","sheets":sheets,"entry":entry}),
            )
            .await;
            let mut meta = preview.body["report"]["meta"].clone();
            assert!(meta.is_object(), "{:?}", preview.body);
            meta["confirmed"] = json!(true);
            let saved = eval_post(app, cookie, &format!("{eval}/imports"),
                json!({"file_name":"rsya.xlsx","sheets":sheets,"entry":entry,"meta":meta,"mode":"skip"})).await;
            assert_eq!(
                saved.body["outcome"]["kind"], "imported",
                "{:?}",
                saved.body
            );
            saved.body["import_id"].clone()
        }
    };
    let before = import("01.11.2026 - 07.11.2026", "1200", "Lead goal 10").await;
    let after = import("09.11.2026 - 15.11.2026", "900", "Lead goal 10").await;
    import("16.11.2026 - 22.11.2026", "750", "Lead goal 10").await;
    let data = call(&app, "GET", &format!("{eval}/data"), c, None, None).await;
    let campaign = data.body["registry"][0]["id"].as_str().unwrap();
    let landing = call(
        &app,
        "PUT",
        &format!("{eval}/registry/{campaign}/landings?placement=yandex_rsya"),
        c,
        Some(
            json!({"level":"group","entity_id":"551","page_key":"fixed:catalog",
                    "checked_url":page,"same_destination":true}),
        ),
        None,
    )
    .await;
    assert_eq!(landing.status, StatusCode::OK, "{:?}", landing.body);

    let change = call(&app, "POST", &format!("{eval}/iterations"), c, Some(json!({
        "campaign_id":campaign,"change_date":"2026-11-08","level":"landing","after":"Исправили страницу",
        "target_metric":"cpa","check_date":"2026-11-15","status":"applied","outcome":"Ручной итог"
    })), None).await;
    assert_eq!(change.status, StatusCode::CREATED, "{:?}", change.body);
    let verified = call(&app, "GET", &format!("{eval}/data"), c, None, None).await;
    let row = &verified.body["iteration_comparisons"][0];
    assert_eq!(row["iteration_id"], change.body["id"]);
    assert_eq!(row["evidence"]["before_report"], before, "{row:?}");
    assert_eq!(row["evidence"]["after_report"], after, "{row:?}");
    assert_eq!(
        row["before"],
        json!({"start":"2026-11-01","end":"2026-11-07"})
    );
    assert_eq!(
        row["after"],
        json!({"start":"2026-11-09","end":"2026-11-15"})
    );
    let delta = &row["delta"];
    assert_eq!(delta["before"], "500");
    assert_eq!(delta["after"], "400");
    let percent: rust_decimal::Decimal =
        delta["relative_percent"].as_str().unwrap().parse().unwrap();
    assert_eq!(percent, rust_decimal::Decimal::from(-20));
    assert_eq!(
        verified.body["journal"][0]["iteration"]["outcome"],
        "Ручной итог"
    );
}

/// «Yandex Direct «Search» workspace» · «История загрузок → Открыть»: an older revision opens with its own rows.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn evaluation_search_history_open(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "eval-search-open@example.com").await;
    let c = Some(cookie.as_str());
    let project = new_project(&app, &cookie).await;
    let eval = format!("/api/projects/{project}/evaluation");
    let commit = format!("{eval}/imports");
    let body = |spend: &str, mode: &str| json!({"file_name": "s.xlsx", "sheets": eval_direct_search(spend), "search_kind": "search", "mode": mode});
    let first = eval_post(&app, &cookie, &commit, body("3 000,50", "skip")).await;
    assert_eq!(
        first.body["outcome"],
        json!({"kind": "imported"}),
        "{:?}",
        first.body
    );
    let old = first.body["import_id"].as_str().unwrap().to_owned();
    let second = eval_post(&app, &cookie, &commit, body("2 000", "update")).await;
    assert_eq!(
        second.body["outcome"]["kind"], "updated",
        "{:?}",
        second.body
    );

    let data = call(&app, "GET", &format!("{eval}/data"), c, None, None).await;
    let panel = &data.body["search"][1];
    assert_eq!(panel["imports"].as_array().unwrap().len(), 2, "{panel:?}");
    assert_ne!(panel["current"]["import"]["id"], old.as_str());

    let opened = format!("{eval}/search/{old}");
    let r = call(&app, "GET", &opened, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["import"]["id"], old.as_str());
    assert_eq!(r.body["import"]["superseded"], true);
    assert_eq!(r.body["rows"].as_array().unwrap().len(), 2);

    let missing = uuid::Uuid::now_v7();
    let r = call(
        &app,
        "GET",
        &format!("{eval}/search/{missing}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let other = register(&app, "eval-search-open-other@example.com").await;
    let r = call(&app, "GET", &opened, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_webmaster_recrawl_refreshes_only_the_saved_product_task(pool: PgPool) {
    use guru_db::{catalog, oauth_accounts, product_yandex, users};
    use guru_integrations::secrets::{TokenCipher, aad};
    use uuid::Uuid;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let stub = MockServer::start().await;
    let app = yandex_app(pool.clone(), &stub.uri());
    let email = "wm-recrawl@example.com";
    let (cookie, project) = yandex_project(&app, email, "https://pizza.example.org").await;
    let c = Some(cookie.as_str());
    let user_id = users::find_by_email(&pool, email)
        .await
        .unwrap()
        .unwrap()
        .id;
    let project_id = Uuid::parse_str(&project).unwrap();
    let p = format!("/api/projects/{project}");
    let url = "https://pizza.example.org/koza";
    let other_url = "https://pizza.example.org/hat";
    let mut products = Vec::new();
    for name in ["Коза", "Шапка Коза"] {
        products.push(
            catalog::create_product(
                &pool,
                user_id,
                project_id,
                catalog::ProductValues {
                    name,
                    continuum: None,
                    description: None,
                    primary_category_id: None,
                    additional_category_ids: &[],
                },
            )
            .await
            .unwrap()
            .unwrap()
            .id,
        );
    }
    let [product_id, other_id] = products.try_into().unwrap();
    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": {"products": {
            (product_id.to_string()): url,
            (other_id.to_string()): other_url
        }}, "infra": [], "channels": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let grant_id = Uuid::new_v4();
    let cipher = TokenCipher::from_base64(YANDEX_KEY).unwrap();
    oauth_accounts::replace(
        &pool,
        &oauth_accounts::NewGrant {
            id: grant_id,
            project_id,
            source: "webmaster",
            connected_by: user_id,
            client_id: "test-client",
            account_id: "555",
            login: "",
            role: "",
            representative: "",
            scopes: "webmaster:hostinfo webmaster:verify",
            access_token: &cipher.seal("wm-token", &aad(grant_id.as_bytes(), "access")),
            refresh_token: &cipher.seal("wm-refresh", &aad(grant_id.as_bytes(), "refresh")),
            expires_at: chrono::Utc::now() + chrono::Duration::hours(1),
        },
    )
    .await
    .unwrap();
    let host = "https:pizza.example.org:443";
    oauth_accounts::bind_resource(
        &pool,
        grant_id,
        &oauth_accounts::Binding {
            resource_id: host,
            owner: "555",
            target: "https://pizza.example.org/",
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let task_id = Uuid::new_v4();
    product_yandex::save_webmaster_recrawl(
        &pool,
        project_id,
        product_id,
        &json!({
            "user_id": "555",
            "host_id": host,
            "task": { "url": url, "task_id": task_id, "status": "queued" }
        }),
    )
    .await
    .unwrap();
    product_yandex::save_values(
        &pool,
        project_id,
        product_id,
        &product_yandex::Values {
            indexed: Some("no".into()),
            manual_index_url: Some(url.to_owned()),
            ..Default::default()
        },
        true,
    )
    .await
    .unwrap();

    let base = format!("{p}/products/{product_id}/traffic-readiness");
    let recrawl = format!("{base}/yandex/webmaster-recrawl");
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(
        r.body["yandex"]["webmaster_recrawl"]["status"], "queued",
        "{:?}",
        r.body
    );
    let other = call(
        &app,
        "GET",
        &format!("{p}/products/{other_id}/traffic-readiness"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(other.body["url"], other_url);
    assert_eq!(other.body["yandex"]["webmaster_recrawl"], Value::Null);

    let r = call(
        &app,
        "POST",
        &recrawl,
        c,
        Some(json!({"action": "send", "url": url})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["yandex"]["webmaster_recrawl"]["task_id"],
        task_id.to_string()
    );
    assert!(stub.received_requests().await.unwrap().is_empty());

    let queue = "/v4/user/555/hosts/https%3Apizza.example.org%3A443/recrawl/queue";
    Mock::given(method("GET"))
        .and(path(format!("{queue}/{task_id}")))
        .and(header("Authorization", "OAuth wm-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "task_id": task_id, "url": url, "state": "DONE"
        })))
        .expect(1)
        .mount(&stub)
        .await;
    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
    let r = call(
        &app,
        "POST",
        &recrawl,
        c,
        Some(json!({"action": "refresh", "url": url})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["yandex"]["webmaster_recrawl"]["status"], "done");
    assert_eq!(r.body["yandex"]["indexed"], "no");
    assert_eq!(stub.received_requests().await.unwrap().len(), 1);

    // Independent saved evidence: a finished recrawl and a confirmed index can
    // coexist with an inconclusive technical check of the same URL.
    let at = chrono::Utc::now();
    guru_db::webmaster_checks::upsert(
        &pool, project_id, "product_index", at, &json!({
            "site":"https://pizza.example.org/", "host_id":host,
            "attempted":[url, other_url], "verified":[url, other_url],
            "confirmed":{
                (url):{"indexed":"yes","source":"important_pages","checked_at":at,"exclusion_reason":null},
                (other_url):{"indexed":"no","source":"important_pages","checked_at":at,"exclusion_reason":"NO_INDEX"}
            }
        }),
    ).await.unwrap();
    product_yandex::save_webmaster_check(
        &pool,
        project_id,
        product_id,
        &json!({
            "target":"https://pizza.example.org/", "checked_at":at,
            "page":{"input":url,"url":url,"name":"","code":null,"available":false,
                "issues":["timeout"],"rule":"","canonical":"","result":"unknown"}
        }),
    )
    .await
    .unwrap();
    let timed_out = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(timed_out.status, StatusCode::OK, "{:?}", timed_out.body);
    let yandex = &timed_out.body["yandex"];
    assert_eq!(yandex["webmaster_recrawl"]["status"], "done");
    assert_eq!(yandex["webmaster_index"]["evidence"]["indexed"], "yes");
    assert_eq!(yandex["webmaster_technical"]["result"], "unknown");
    assert_eq!(yandex["webmaster_technical"]["issues"], json!(["timeout"]));
    let step = yandex["services"]
        .as_array()
        .unwrap()
        .iter()
        .find(|service| service["id"] == "product-yandex-webmaster")
        .unwrap();
    assert_eq!(step["steps"][0]["can_confirm"], false);

    let other = call(
        &app,
        "GET",
        &format!("{p}/products/{other_id}/traffic-readiness"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(other.body["url"], other_url);
    assert_eq!(
        other.body["yandex"]["webmaster_index"]["evidence"]["indexed"],
        "no"
    );
    assert!(other.body["yandex"]["webmaster_technical"].is_null());
    assert!(other.body["yandex"]["webmaster_recrawl"].is_null());
    assert_eq!(stub.received_requests().await.unwrap().len(), 1);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_webmaster_recrawl_keeps_accepted_tasks_when_quota_runs_out(pool: PgPool) {
    use guru_db::{oauth_accounts, users, webmaster_checks};
    use guru_domain::site_check::{self, Verdict};
    use guru_domain::webmaster_audit as audit;
    use guru_integrations::secrets::{TokenCipher, aad};
    use uuid::Uuid;
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let stub = MockServer::start().await;
    let app = yandex_app(pool.clone(), &stub.uri());
    let email = "wm-company-recrawl@example.com";
    let origin = "https://pizza.example.org/";
    let catalog = "https://pizza.example.org/catalog";
    let about = "https://pizza.example.org/about";
    let blocked = "https://pizza.example.org/contacts";
    let service = "https://pizza.example.org/404";
    let (cookie, project) = yandex_project(&app, email, origin).await;
    let c = Some(cookie.as_str());
    let project_id = Uuid::parse_str(&project).unwrap();
    let user_id = users::find_by_email(&pool, email)
        .await
        .unwrap()
        .unwrap()
        .id;
    let p = format!("/api/projects/{project}");
    let readiness = format!("{p}/traffic-readiness");
    let uri = format!("{readiness}/webmaster/recrawl");

    let grant_id = Uuid::new_v4();
    let cipher = TokenCipher::from_base64(YANDEX_KEY).unwrap();
    oauth_accounts::replace(
        &pool,
        &oauth_accounts::NewGrant {
            id: grant_id,
            project_id,
            source: "webmaster",
            connected_by: user_id,
            client_id: "test-client",
            account_id: "555",
            login: "",
            role: "",
            representative: "",
            scopes: "webmaster:hostinfo webmaster:verify",
            access_token: &cipher.seal("wm-token", &aad(grant_id.as_bytes(), "access")),
            refresh_token: &cipher.seal("wm-refresh", &aad(grant_id.as_bytes(), "refresh")),
            expires_at: chrono::Utc::now() + chrono::Duration::hours(1),
        },
    )
    .await
    .unwrap();
    oauth_accounts::bind_resource(
        &pool,
        grant_id,
        &oauth_accounts::Binding {
            resource_id: "https:pizza.example.org:443",
            owner: "555",
            target: origin,
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let r = call(
        &app,
        "PUT",
        &format!("{p}/marketing-system"),
        c,
        Some(json!({"platform": {"fixed": {
            "catalog": catalog, "about": about, "contacts": blocked, "not_found": service
        }}, "infra": [], "channels": []})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &readiness, c, None, None).await;
    assert_eq!(
        r.body["webmaster"]["recrawl"]["unchecked"], 4,
        "{:?}",
        r.body["webmaster"]
    );
    assert_eq!(r.body["webmaster"]["recrawl"]["pages"], json!([]));
    assert!(stub.received_requests().await.unwrap().is_empty());

    let known: Vec<_> = [origin, catalog, about, blocked, service]
        .into_iter()
        .map(|url| audit::KnownPage {
            url: url.into(),
            name: String::new(),
            indexable: url != service,
            service_404: url == service,
        })
        .collect();
    let checked: Vec<_> = [origin, catalog, about, blocked]
        .into_iter()
        .map(|url| {
            (
                true,
                audit::PageResult {
                    input: url.into(),
                    url: url.into(),
                    name: String::new(),
                    code: Some(200),
                    available: true,
                    issues: if url == blocked {
                        vec!["noindex".into()]
                    } else {
                        vec![]
                    },
                    rule: String::new(),
                    canonical: String::new(),
                    not_started: None,
                    result: if url == blocked {
                        Verdict::Failed
                    } else {
                        Verdict::Passed
                    },
                },
            )
        })
        .collect();
    let target = site_check::target(origin).unwrap();
    let at = chrono::Utc::now();
    let observation = audit::summarize(
        audit::Crawl {
            target: &target,
            settings: audit::settings(origin, &known),
            robots: None,
            files: Vec::new(),
            skipped: 0,
            locations: &[],
            pages: Vec::new(),
            remaining: &[],
            total: checked.len(),
            at,
        },
        &checked,
        None,
    );
    webmaster_checks::upsert(
        &pool,
        project_id,
        "pages",
        at,
        &serde_json::to_value(&observation).unwrap(),
    )
    .await
    .unwrap();

    let r = call(&app, "GET", &readiness, c, None, None).await;
    assert_eq!(
        r.body["webmaster"]["recrawl"]["unchecked"], 0,
        "{:?}",
        r.body["webmaster"]
    );
    let pages = r.body["webmaster"]["recrawl"]["pages"].as_array().unwrap();
    assert_eq!(
        pages
            .iter()
            .map(|p| p["url"].as_str().unwrap())
            .collect::<std::collections::BTreeSet<_>>(),
        [origin, catalog, about].into()
    );
    let r = call(
        &app,
        "POST",
        &uri,
        c,
        Some(json!({"action": "send", "urls": [blocked, service]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert!(
        r.body["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["error"] == "recrawl_check_required")
    );
    assert!(stub.received_requests().await.unwrap().is_empty());

    let queue = "/v4/user/555/hosts/https%3Apizza.example.org%3A443/recrawl/queue";
    let accepted = Uuid::new_v4();
    let already = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path(queue))
        .and(header("Authorization", "OAuth wm-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "tasks": [{"url": catalog, "task_id": already, "state": "IN_PROGRESS"}]
        })))
        .expect(1)
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path(queue))
        .and(body_json(json!({"url": origin})))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({"task_id": accepted})))
        .expect(1)
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path(queue))
        .and(body_json(json!({"url": about})))
        .respond_with(
            ResponseTemplate::new(429).set_body_json(json!({"error_code": "QUOTA_EXCEEDED"})),
        )
        .expect(1)
        .mount(&stub)
        .await;
    let r = call(
        &app,
        "POST",
        &uri,
        c,
        Some(json!({"action": "send", "urls": [origin, catalog, about]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["results"][0]["task"]["task_id"],
        accepted.to_string()
    );
    assert_eq!(r.body["results"][1]["task"]["task_id"], already.to_string());
    assert_eq!(r.body["results"][1]["reused"], true);
    assert_eq!(r.body["results"][2]["error"], "recrawl_quota_exceeded");
    assert_eq!(r.body["results"][2]["task"], Value::Null);
    let r = call(
        &app,
        "POST",
        &uri,
        c,
        Some(json!({"action": "send", "urls": [origin]})),
        None,
    )
    .await;
    assert_eq!(r.body["results"][0]["reused"], true);
    assert_eq!(stub.received_requests().await.unwrap().len(), 3);

    Mock::given(method("GET"))
        .and(path(format!("{queue}/{accepted}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "url": origin, "task_id": accepted, "state": "DONE"
        })))
        .expect(1)
        .mount(&stub)
        .await;
    let r = call(
        &app,
        "POST",
        &uri,
        c,
        Some(json!({"action": "refresh", "urls": [origin]})),
        None,
    )
    .await;
    assert_eq!(r.body["results"][0]["task"]["status"], "done");
    let current = call(&app, "GET", &readiness, c, None, None).await;
    let saved = current.body["webmaster"]["recrawl"]["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["url"] == origin)
        .unwrap();
    assert_eq!(saved["task"]["status"], "done");
    assert_eq!(
        current.body["webmaster"]["pages"],
        serde_json::to_value(&observation).unwrap()
    );
}

/// docs/domain/01-gates-0-2.md «Яндекс Вебмастер · автоматические проверки»: «Проверить Вебмастер» reads the
/// diagnostics and Sitemap of the bound host and decides 1.1 / 1.2 / 2.2 / 3.4; without a grant the read records
/// `authorization_required` and the steps stay with the user's marks. The `.test` site is never crawled.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_readiness_webmaster_audit(pool: PgPool) {
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};
    let stub = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("code=wm&"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"access_token": "wm-token", "refresh_token": "wm-ref", "expires_in": 3600,
                   "token_type": "bearer", "scope": "webmaster:hostinfo webmaster:verify"}),
        ))
        .mount(&stub)
        .await;
    let get = |p: &str, body: Value| {
        Mock::given(method("GET"))
            .and(path(p.to_owned()))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
    };
    get("/v4/user", json!({"user_id": 555})).mount(&stub).await;
    get(
        "/v4/user/555/hosts",
        json!({"hosts": [{"host_id": "https:pizza.test:443", "ascii_host_url": "https://pizza.test/", "verified": true}]}),
    )
    .mount(&stub)
    .await;
    let host = "/v4/user/555/hosts/https%3Apizza.test%3A443";
    get(
        host,
        json!({"host_id": "https:pizza.test:443", "verified": true}),
    )
    .mount(&stub)
    .await;
    get(
        &format!("{host}/verification"),
        json!({"verification_state": "VERIFIED"}),
    )
    .mount(&stub)
    .await;
    get(
        &format!("{host}/diagnostics"),
        json!({"problems": {"NO_SITEMAPS": {"severity": "CRITICAL", "state": "PRESENT"},
                            "DNS_ERROR": {"severity": "FATAL", "state": "ABSENT"}}}),
    )
    .mount(&stub)
    .await;
    get(&format!("{host}/sitemaps"), json!({"sitemaps": []}))
        .mount(&stub)
        .await;

    let app = yandex_app(pool.clone(), &stub.uri());
    let (cookie, project) =
        yandex_project(&app, "wm-audit@example.com", "https://pizza.test").await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");
    let state = |body: &Value, s: usize, i: usize| {
        body["webmaster"]["sections"][s]["steps"][i]["state"].clone()
    };

    // No grant yet: the read is recorded as `authorization_required` and decides nothing.
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["webmaster"]["connection"]["state"], "not_connected");
    assert!(r.body["webmaster"]["api"].is_null());
    let r = call(
        &app,
        "POST",
        &format!("{base}/webmaster/pages"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(
        r.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "a reserved name is never crawled"
    );
    let r = call(
        &app,
        "POST",
        &format!("{base}/webmaster/audit"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let w = &r.body["webmaster"];
    assert_eq!(w["api"]["status"], "unavailable");
    assert_eq!(w["api"]["error"], "authorization_required");
    assert!(w["pages"].is_null());
    assert_eq!(state(&r.body, 0, 1), "not_started");

    // Connect and bind Webmaster in the passport, then check again.
    let (url, binding) = yandex_connect(&app, &cookie, &project, "webmaster").await;
    let query = format!("state={}&code=wm&cid=1", yandex_query(&url)["state"]);
    let (_, location) = yandex_callback(&app, &query, &[&cookie, &binding]).await;
    assert!(location.ends_with("result=authorized"), "{location}");
    let d = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/yandex/webmaster/discover"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(d.body["view"]["state"], "connected", "{:?}", d.body);
    let r = call(
        &app,
        "POST",
        &format!("{base}/webmaster/audit"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let w = &r.body["webmaster"];
    assert_eq!(w["connection"]["state"], "connected");
    assert_eq!(w["api"]["status"], "connected", "{:?}", w["api"]);
    assert_eq!(w["api"]["target"], "https://pizza.test/");
    let diag = &w["api"]["reports"]["diagnostics"];
    assert_eq!(diag["issues"][0]["code"], "NO_SITEMAPS");
    assert_eq!(diag["issues"].as_array().unwrap().len(), 1);
    assert_eq!(w["api"]["reports"]["sitemaps"]["files"], json!([]));
    assert_eq!(
        state(&r.body, 0, 0),
        "ready",
        "1.1 · the https host is in Webmaster"
    );
    assert_eq!(
        state(&r.body, 0, 1),
        "ready",
        "1.2 · rights confirmed by the API"
    );
    assert_eq!(state(&r.body, 1, 0), "not_started", "2.1 · crawl only");
    assert_eq!(
        state(&r.body, 1, 1),
        "needs_check",
        "2.2 · Yandex found no Sitemap"
    );
    assert_eq!(
        state(&r.body, 2, 0),
        "needs_check",
        "3.4 · Sitemap to reconcile"
    );
    assert_eq!(r.body["webmaster"]["sections"][0]["status"], "ready");

    // One stored read per source; another member's project is not reachable.
    let rows: Vec<(String,)> = sqlx::query_as("select kind from webmaster_checks")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(rows, [("api".to_owned(),)]);
    let other = register(&app, "wm-other@example.com").await;
    let r = call(
        &app,
        "POST",
        &format!("{base}/webmaster/audit"),
        Some(other.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// docs/domain/01-gates-0-2.md «Семантика страницы · выбор из «Семантики и спроса»». Regression: the page list had no
/// way to take a phrase of the product's «Семантика и спрос»; it had to be typed again and kept no link to its source.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn page_semantics_pick_from_product_demand(pool: PgPool) {
    let app = app(pool, true);
    let cookie = register(&app, "owner@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}");
    let audit = format!("{base}/site-audit");
    // A product without a continuum has both «Карточка товара» and «Страница услуги»; the second product is a good.
    let mut ids = Vec::new();
    for (name, body) in [
        ("Коза", json!({"name": "Коза"})),
        (
            "Козлик",
            json!({"name": "Козлик", "continuum": "pure_product"}),
        ),
    ] {
        let r = call(
            &app,
            "POST",
            &format!("{base}/products"),
            c,
            Some(body),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::CREATED, "{name}: {:?}", r.body);
        let id = r.body["id"].as_str().unwrap().to_owned();
        let r = call(
            &app,
            "POST",
            &format!("{audit}/product-pages/{id}"),
            c,
            None,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        ids.push(id);
    }
    let (one, two) = (ids[0].clone(), ids[1].clone());
    let r = call(
        &app,
        "POST",
        &format!("{audit}/service-pages/{one}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let demand = |p: &str| format!("{base}/products/{p}/demand");
    let add = async |p: &str, value: &str, relevance: Option<&str>| {
        let r = call(
            &app,
            "POST",
            &format!("{}/phrases", demand(p)),
            c,
            Some(json!({"value": value})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        if let Some(rel) = relevance {
            let r = call(
                &app,
                "PUT",
                &format!("{}/relevance", demand(p)),
                c,
                Some(json!({"key": value, "relevance": rel})),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        }
    };
    add(&one, "текстильная коза", Some("high")).await;
    add(&one, "символ года 2027 купить", Some("medium")).await;
    add(&one, "купить подвеску коза", Some("low")).await;
    add(&one, "коза ручной работы", None).await;
    // The same text in another product is another row.
    add(&two, "текстильная коза", Some("high")).await;
    add(&two, "коза из льна", Some("high")).await;
    let before = call(&app, "GET", &demand(&one), c, None, None).await.body;

    let card = format!("product:{one}");
    let service = format!("service:{one}");
    let sources = async |page: &str| {
        let r = call(
            &app,
            "GET",
            &format!("{audit}/semantics/sources?page={page}"),
            c,
            None,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        r.body
    };
    let pick = async |page: &str, key: &str| {
        call(
            &app,
            "POST",
            &format!("{audit}/semantics/pick"),
            c,
            Some(json!({"page": page, "key": key})),
            None,
        )
        .await
    };
    let page_of = |body: &Value, page: &str| -> Value {
        body["semantics"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["page"] == page)
            .cloned()
            .unwrap_or(Value::Null)
    };

    // «Высокая» offered by default, «Средняя» on request; «Низкая» and «Не оценено» are only counted.
    let s = sources(&card).await;
    assert_eq!(s["offers"][0]["phrase"], "текстильная коза");
    assert_eq!(s["offers"][0]["recommended"], true);
    assert_eq!(s["offers"][0]["on_page"], "absent");
    assert_eq!(s["offers"][1]["phrase"], "символ года 2027 купить");
    assert_eq!(s["offers"][1]["recommended"], false);
    assert_eq!(s["offers"].as_array().unwrap().len(), 2);
    assert_eq!(
        (s["low"].clone(), s["unrated"].clone()),
        (json!(1), json!(1))
    );
    for key in ["купить подвеску коза", "коза ручной работы"] {
        assert_eq!(
            pick(&card, key).await.status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    // Another product's phrase is not a source of this page.
    assert_eq!(
        pick(&card, "коза из льна").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Pick once: the phrase lands on this page only, with its source; nothing else is filled.
    let before_audit = call(&app, "GET", &audit, c, None, None).await.body;
    let r = pick(&card, "текстильная коза").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let mine = |body: &Value, list: &str| -> Value {
        body[list]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["product_id"] == one.as_str())
            .cloned()
            .unwrap()
    };
    assert_eq!(
        mine(&r.body, "products")["fields"]["seo_keywords"],
        "текстильная коза"
    );
    for field in ["h1", "seo_title", "seo_description"] {
        assert_eq!(
            mine(&r.body, "products")["fields"].get(field),
            mine(&before_audit, "products")["fields"].get(field),
            "{field}"
        );
    }
    assert_eq!(
        mine(&r.body, "products")["status"],
        mine(&before_audit, "products")["status"]
    );
    assert_eq!(
        mine(&r.body, "services")["status"],
        mine(&before_audit, "services")["status"]
    );
    let kw = &page_of(&r.body, &card)["keywords"][0];
    assert_eq!(kw["link"]["product_id"], one.as_str());
    assert_eq!(kw["link"]["relevance"], "high");
    assert_eq!(page_of(&r.body, &service), Value::Null);
    assert_eq!(page_of(&r.body, &format!("product:{two}")), Value::Null);
    // Picked again: no duplicate.
    let r = pick(&card, "текстильная коза").await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        mine(&r.body, "products")["fields"]["seo_keywords"],
        "текстильная коза"
    );
    // After a reload: phrase, relevance and source.
    let s = sources(&card).await;
    assert_eq!(s["offers"][0]["on_page"], "linked");
    assert_eq!(s["links"][0]["key"], "текстильная коза");
    assert_eq!(s["links"][0]["status"], "current");
    assert_eq!(s["links"][0]["relevance"], "high");
    assert_eq!(s["links"][0]["stored"], true);
    // The other page of the product and the other product see no link.
    assert_eq!(sources(&service).await["links"], json!([]));
    assert_eq!(sources(&service).await["offers"][0]["on_page"], "absent");
    let s = sources(&format!("product:{two}")).await;
    assert_eq!(s["links"], json!([]));
    assert_eq!(s["offers"][0]["on_page"], "absent");
    assert_eq!(s["offers"].as_array().unwrap().len(), 2);
    // «Семантика и спрос» is unchanged by a pick (no new row, same status).
    let after = call(&app, "GET", &demand(&one), c, None, None).await.body;
    assert_eq!(after["status"], before["status"]);
    assert_eq!(after["progress"], before["progress"]);
    assert_eq!(
        after["phrases"].as_array().unwrap().len(),
        before["phrases"].as_array().unwrap().len()
    );

    // A query typed by hand and imported metrics stay; picking it only records the link.
    let r = call(
        &app,
        "POST",
        &format!("{audit}/semantics/import"),
        c,
        Some(json!({"page": card, "mode": "add", "rows": [["Фраза", "Показов/мес"], ["Символ года 2027 Купить", "120"]]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(sources(&card).await["offers"][1]["on_page"], "manual");
    let r = pick(&card, "символ года 2027 купить").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let kw = &page_of(&r.body, &card)["keywords"][1];
    assert_eq!(kw["value"], "Символ года 2027 Купить");
    assert_eq!(kw["metrics"]["vol"], "120");
    assert_eq!(kw["link"]["relevance"], "medium");

    // The source rated lower, then removed: the query stays, with the reason, and is not offered.
    let rate = async |rel: Value| {
        let r = call(
            &app,
            "PUT",
            &format!("{}/relevance", demand(&one)),
            c,
            Some(json!({"key": "текстильная коза", "relevance": rel})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    };
    rate(json!("medium")).await;
    assert_eq!(sources(&card).await["links"][0]["status"], "rating_dropped");
    rate(json!("low")).await;
    let s = sources(&card).await;
    assert_eq!(s["links"][0]["status"], "not_recommended");
    assert!(
        s["offers"]
            .as_array()
            .unwrap()
            .iter()
            .all(|o| o["key"] != "текстильная коза")
    );
    rate(Value::Null).await;
    assert_eq!(
        sources(&card).await["links"][0]["status"],
        "not_recommended"
    );
    // «×» in «Семантика и спрос» moves the phrase to «Кандидаты из карточки»: the page query and its link go.
    let r = call(
        &app,
        "POST",
        &format!("{}/phrases/to-candidates", demand(&one)),
        c,
        Some(json!({"key": "текстильная коза"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert!(
        r.body["card"]["keywords"]
            .as_array()
            .unwrap()
            .iter()
            .any(|k| k["value"] == "текстильная коза" && k["status"] == "draft")
    );
    let r = call(&app, "GET", &audit, c, None, None).await;
    let kws = page_of(&r.body, &card)["keywords"].clone();
    assert_eq!(kws.as_array().unwrap().len(), 1);
    assert_eq!(kws[0]["value"], "Символ года 2027 Купить");

    // «×» removes the query and its link; manual edits work as before.
    let r = call(
        &app,
        "PUT",
        &format!("{audit}/semantics"),
        c,
        Some(json!({"page": card, "keywords": ["Символ года 2027 Купить", "своя фраза"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let kws = page_of(&r.body, &card)["keywords"].clone();
    assert_eq!(kws.as_array().unwrap().len(), 2);
    assert_eq!(kws[0]["link"]["relevance"], "medium");
    assert_eq!(kws[1]["link"], Value::Null);
    assert_eq!(sources(&card).await["links"].as_array().unwrap().len(), 1);

    // Only product pages pick from «Семантика и спрос».
    let r = call(
        &app,
        "GET",
        &format!("{audit}/semantics/sources?page=home"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn company_advertising_page_checks_follow_the_current_page_counter_and_goal(pool: PgPool) {
    use guru_db::metrika_company;
    use sqlx::types::Json;
    use uuid::Uuid;

    let app = yandex_app(pool.clone(), "http://127.0.0.1:1");
    let (cookie, project) = yandex_project(
        &app,
        "company-page-traffic@example.com",
        "https://shop.example/",
    )
    .await;
    let project_id = Uuid::parse_str(&project).unwrap();
    let c = Some(cookie.as_str());
    let root = format!("/api/projects/{project}");
    let checks = format!("{root}/traffic-readiness/company-direct-pages");
    let platform = |catalog: &str, version: &str| {
        let path = format!("{root}/marketing-system");
        let body = json!({"platform":{"fixed":{"catalog":catalog,"contacts":"/contacts"}},
            "infra":[],"channels":[]});
        let version = version.to_owned();
        let app = &app;
        async move { call(app, "PUT", &path, c, Some(body), Some(&version)).await }
    };
    assert_eq!(platform("/kollekcii", "0").await.status, StatusCode::OK);
    let mut metrika = metrika_company::Values {
        counter_id: Some("123".into()),
        primary_goal_id: Some("1001".into()),
        primary_goal_name: Some("Запрос".into()),
        primary_goal_counter: Some("123".into()),
        primary_goal_state: Some("works".into()),
        ..Default::default()
    };
    metrika_company::save(&pool, project_id, &metrika)
        .await
        .unwrap();
    let grant = Uuid::new_v4();
    sqlx::query(
        "insert into oauth_accounts
         (id, project_id, source, connected_by, client_id, account_id, scopes,
          access_token, refresh_token, expires_at, resource_id, resource_target,
          access, checked_at)
         select $1, $2, 'metrika', id, 'test-client', '7', 'metrika:read',
                ''::bytea, ''::bytea, now(), '123', 'https://shop.example/', 'available', now()
         from users where email = 'company-page-traffic@example.com'",
    )
    .bind(grant)
    .bind(project_id)
    .execute(&pool)
    .await
    .unwrap();
    let test_id = Uuid::new_v4();
    metrika_company::start_control_view(
        &pool,
        project_id,
        test_id,
        "https://shop.example/contacts",
        "123",
    )
    .await
    .unwrap();
    metrika_company::finish_control_view_check(
        &pool,
        project_id,
        test_id,
        "confirmed",
        Some(chrono::Utc::now().naive_utc()),
    )
    .await
    .unwrap();
    let read = || call(&app, "GET", &checks, c, None, None);
    let page = |body: &Value, key| {
        body.as_array()
            .unwrap()
            .iter()
            .find(|row| row["page"]["key"] == key)
            .unwrap()
            .clone()
    };
    let catalog = "https://shop.example/kollekcii";
    let at = chrono::Utc::now();
    guru_db::company_page_traffic::save(
        &pool,
        project_id,
        &guru_db::company_page_traffic::Observation {
            page_key: "fixed:catalog".into(),
            kind: "url".into(),
            page_url: catalog.into(),
            checked_at: at,
            counter_id: None,
            goal_id: None,
            confirmed: true,
            url_result: Some(Json(json!({
                "product_url":catalog, "final_url":catalog, "http_status":200,
                "result":"failed", "utm_preserved":false, "issues":["utm_changed"],
                "error":null, "checked_at":at
            }))),
        },
    )
    .await
    .unwrap();
    let save = |page_key: &str, url: &str, check| {
        let body = json!({"page_key":page_key,"page_url":url,"check":check});
        let (app, checks) = (&app, &checks);
        async move { call(app, "POST", checks, c, Some(body), None).await }
    };
    let counter = json!({"kind":"counter","counter_id":"123","confirmed":true});
    let action = json!({"kind":"action","counter_id":"123","goal_id":"1001","confirmed":true});
    assert_eq!(
        save("fixed:catalog", catalog, counter).await.status,
        StatusCode::OK
    );
    let tested = save("fixed:catalog", catalog, action.clone()).await;
    assert_eq!(tested.status, StatusCode::OK, "{:?}", tested.body);
    let report = page(&tested.body, "fixed:catalog");
    assert_eq!(report["url_check"]["issues"], json!(["utm_changed"]));
    assert_eq!(report["counter_evidence"]["source"], "manual");
    assert_eq!(report["action_evidence"]["source"], "manual");
    let contacts = page(&tested.body, "fixed:contacts");
    assert_eq!(contacts["url_check"], Value::Null);
    assert_eq!(contacts["counter_evidence"]["source"], "control_view");
    assert_eq!(contacts["action_evidence"], Value::Null);

    let tracking = call(
        &app,
        "GET",
        &format!("{checks}/tracking?page_key=fixed%3Acatalog"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(tracking.status, StatusCode::OK);
    assert_eq!(tracking.body["state"], "no_campaign");
    let campaign = Uuid::new_v4();
    sqlx::query(
        "insert into evaluation_campaigns (id, project_id, tool, family, account_id, external_id, name)
         values ($1,$2,'yandex_search','yandex_direct','shop','777','Company catalog')",
    ).bind(campaign).bind(project_id).execute(&pool).await.unwrap();
    sqlx::query(
        "insert into evaluation_campaign_landings
             (id,campaign_id,placement,entity_kind,entity_id,page_key,page_url,confirmed_url)
         values ($1,$2,'yandex_search','campaign','','fixed:catalog',$3,$3)",
    )
    .bind(Uuid::new_v4())
    .bind(campaign)
    .bind(catalog)
    .execute(&pool)
    .await
    .unwrap();
    let tracking_page = |key| {
        let path = format!("{checks}/tracking?page_key=fixed%3A{key}");
        let app = &app;
        async move { call(app, "GET", &path, c, None, None).await }
    };
    let catalog_tracking = tracking_page("catalog").await;
    assert_eq!(catalog_tracking.body["state"], "account_unavailable");
    assert_eq!(catalog_tracking.body["omissions"][0]["campaign_id"], "777");
    assert_eq!(tracking_page("contacts").await.body["state"], "no_campaign");

    metrika.primary_goal_id = Some("1002".into());
    metrika_company::save(&pool, project_id, &metrika)
        .await
        .unwrap();
    let new_goal = page(&read().await.body, "fixed:catalog");
    assert_eq!(new_goal["action_evidence"], Value::Null);
    assert_eq!(new_goal["counter_evidence"]["source"], "manual");
    assert_eq!(new_goal["url_check"]["issues"], json!(["utm_changed"]));
    assert_eq!(
        save("fixed:catalog", catalog, action).await.status,
        StatusCode::CONFLICT
    );
    assert_eq!(platform("/Kollekcii", "1").await.status, StatusCode::OK);
    assert_eq!(tracking_page("catalog").await.body["state"], "no_campaign");
    let changed = read().await.body;
    assert_eq!(page(&changed, "fixed:catalog")["url_check"], Value::Null);
    assert_eq!(
        page(&changed, "fixed:catalog")["counter_evidence"],
        Value::Null
    );
    assert_eq!(
        page(&changed, "fixed:contacts")["counter_evidence"]["source"],
        "control_view"
    );

    metrika.counter_id = Some("456".into());
    metrika_company::save(&pool, project_id, &metrika)
        .await
        .unwrap();
    assert_eq!(
        page(&read().await.body, "fixed:contacts")["counter_evidence"],
        Value::Null
    );
    assert_eq!(
        save("fixed:catalog", catalog, json!({"kind":"url"}))
            .await
            .status,
        StatusCode::CONFLICT
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn market_assessment_scope_and_evidence(pool: PgPool) {
    let app = app(pool, true);
    let owner = register(&app, "market-owner@example.com").await;
    let other = register(&app, "market-other@example.com").await;
    let project = new_project(&app, &owner).await;
    let c = Some(owner.as_str());
    let base = format!("/api/projects/{project}");
    let r = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(json!({"name":"Product"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let product = r.body["id"].as_str().unwrap();
    let company_uri = format!("{base}/market-assessment");
    let product_uri = format!("{company_uri}?product_id={product}");
    let payload = json!({"category":"Gifts", "segment":"Holiday gifts", "geography":"Region", "service_conditions":"Delivery", "start":"2026-12-01", "end":"2026-12-31", "unit":"orders", "tam":null, "sam":null, "capacity":null, "forecast_matches_market":false});
    let r = call(&app, "GET", &company_uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body["assessment"].is_null());
    let r = call(&app, "PUT", &company_uri, c, Some(payload.clone()), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &product_uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body["assessment"].is_null());
    let mut product_payload = payload.clone();
    product_payload["sam"] = json!({"low":"100","high":"200","source":"Survey","source_date":"2026-12-01","method":"Estimate","assumptions":"No overlap","evidence":"hypothesis","confidence":"low"});
    let r = call(
        &app,
        "PUT",
        &product_uri,
        c,
        Some(product_payload.clone()),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &product_uri, c, None, None).await;
    assert_eq!(r.body["assessment"]["sam"]["evidence"], "hypothesis");
    let r = call(&app, "GET", &company_uri, c, None, None).await;
    assert!(r.body["assessment"]["sam"].is_null());
    product_payload["sam"]["low"] = json!("300");
    let r = call(&app, "PUT", &product_uri, c, Some(product_payload), None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(&app, "GET", &company_uri, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &company_uri,
        Some(other.as_str()),
        Some(payload),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn metrika_write_upgrade_preserves_existing_bound_counter(pool: PgPool) {
    use guru_db::{metrika_company, oauth_accounts, users};
    use guru_integrations::secrets::{TokenCipher, aad};
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};
    let stub = MockServer::start().await;
    let app = yandex_app(pool.clone(), &stub.uri());
    let email = "page-goals-upgrade@example.com";
    let (cookie, project) = yandex_project(&app, email, "https://shop.example").await;
    let (_, other) = yandex_project(
        &app,
        "other-page-goals@example.com",
        "https://other.example",
    )
    .await;
    let user = users::find_by_email(&pool, email)
        .await
        .unwrap()
        .unwrap()
        .id;
    let project_id = uuid::Uuid::parse_str(&project).unwrap();
    let grant = uuid::Uuid::new_v4();
    let cipher = TokenCipher::from_base64(YANDEX_KEY).unwrap();
    oauth_accounts::replace(
        &pool,
        &oauth_accounts::NewGrant {
            id: grant,
            project_id,
            source: "metrika",
            connected_by: user,
            client_id: "test-client",
            account_id: "555",
            login: "owner",
            role: "",
            representative: "",
            scopes: "metrika:read",
            access_token: &cipher.seal("read", &aad(grant.as_bytes(), "access")),
            refresh_token: &cipher.seal("refresh", &aad(grant.as_bytes(), "refresh")),
            expires_at: chrono::Utc::now() + chrono::Duration::hours(1),
        },
    )
    .await
    .unwrap();
    metrika_company::save(
        &pool,
        project_id,
        &metrika_company::Values {
            counter_id: Some("123".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    oauth_accounts::bind_resource(
        &pool,
        grant,
        &oauth_accounts::Binding {
            resource_id: "123",
            target: "https://shop.example/",
            ..Default::default()
        },
    )
    .await
    .unwrap();
    Mock::given(method("GET"))
        .and(path("/management/v1/counter/123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "counter":{"id":123,"site":"shop.example","permission":"own","visit_threshold":1800}
        })))
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path("/management/v1/counter/123/goals"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"goals":[]})))
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("code=write-code"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token":"write", "refresh_token":"new-refresh", "expires_in":3600,
            "token_type":"bearer"
        })))
        .mount(&stub)
        .await;
    let root = format!("/api/projects/{project}");
    let endpoint = format!("{root}/traffic-readiness/metrika/page-goals");
    let read = || call(&app, "GET", &endpoint, Some(&cookie), None, None);
    let initial = read().await;
    assert_eq!(initial.status, StatusCode::OK, "{:?}", initial.body);
    assert_eq!(initial.body["write_scope"], false);
    assert_eq!(initial.body["write_permission"], true);
    assert_eq!(initial.body["visit_timeout_seconds"], 1800);
    assert_eq!(initial.body["counter"], "123");
    assert_eq!(
        call(
            &app,
            "GET",
            &format!("/api/projects/{other}/traffic-readiness/metrika/page-goals"),
            Some(&cookie),
            None,
            None
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let authorize_path = format!("{root}/yandex/metrika/connect?metrika_write=true");
    let authorize = || call(&app, "POST", &authorize_path, Some(&cookie), None, None);
    let r = authorize().await;
    assert_eq!(r.status, StatusCode::OK);
    let url = url::Url::parse(r.body["url"].as_str().unwrap()).unwrap();
    let pairs: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
    let query = format!("state={}&error=invalid_scope", pairs["state"]);
    let (_, location) = yandex_callback(&app, &query, &[&cookie, &r.cookie.unwrap()]).await;
    assert!(
        location.ends_with("result=metrika_write_scope_unavailable"),
        "{location}"
    );
    let unchanged = oauth_accounts::get(&pool, user, project_id, "metrika")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unchanged.id, grant);
    assert_eq!(unchanged.account_id, "555");
    assert_eq!(unchanged.resource_id.as_deref(), Some("123"));
    assert_eq!(unchanged.scopes, "metrika:read");
    assert_eq!(read().await.body["write_scope"], false);

    for (account_id, result) in [("999", "binding_mismatch"), ("555", "authorized")] {
        let identity = Mock::given(method("GET"))
            .and(path("/info"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"id":account_id,"login":"owner"})),
            )
            .mount_as_scoped(&stub)
            .await;
        let r = authorize().await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        let url = url::Url::parse(r.body["url"].as_str().unwrap()).unwrap();
        let pairs: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(pairs["scope"], "metrika:read metrika:write");
        let query = format!("state={}&code=write-code", pairs["state"]);
        let (_, location) = yandex_callback(&app, &query, &[&cookie, &r.cookie.unwrap()]).await;
        assert!(
            location.ends_with(&format!("result={result}")),
            "{location}"
        );
        drop(identity);
        let current = oauth_accounts::get(&pool, user, project_id, "metrika")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(current.id, grant);
        assert_eq!(current.resource_id.as_deref(), Some("123"));
        assert_eq!(current.account_id, "555");
        assert_eq!(
            current.scopes.contains("metrika:write"),
            result == "authorized"
        );
    }
    assert_eq!(read().await.body["write_scope"], true);
    let evidence = json!([{
        "draft":{"name":"Shoes","path":"/category"},
        "expression":r"^https?://shop\.example/category(?:\?.*)?$",
        "counter":"123","target":"https://shop.example/","grant_id":grant,
        "checked_at":chrono::Utc::now(),"status":"error","error":"goal_conflict"
    }]);
    let mut tx = pool.begin().await.unwrap();
    assert!(
        metrika_company::lock_page_goals(&mut tx, "123")
            .await
            .unwrap()
    );
    let mut second_tx = pool.begin().await.unwrap();
    assert!(
        !metrika_company::lock_page_goals(&mut second_tx, "123")
            .await
            .unwrap()
    );
    second_tx.rollback().await.unwrap();
    assert!(
        metrika_company::lock_page_goal_grant(&mut tx, user, grant, "123", "https://shop.example/")
            .await
            .unwrap()
    );
    assert!(
        !metrika_company::lock_page_goal_grant(
            &mut tx,
            user,
            grant,
            "123",
            "https://other.example/"
        )
        .await
        .unwrap()
    );
    assert!(
        metrika_company::save_page_goal_evidence(&mut tx, user, project_id, &evidence)
            .await
            .unwrap()
    );
    assert!(
        !metrika_company::save_page_goal_evidence(
            &mut tx,
            user,
            uuid::Uuid::parse_str(&other).unwrap(),
            &evidence
        )
        .await
        .unwrap()
    );
    tx.commit().await.unwrap();
    assert_eq!(read().await.body["evidence"][0]["error"], "goal_conflict");
    assert_eq!(read().await.body["evidence"][0]["draft"]["name"], "Shoes");
    assert_eq!(
        metrika_company::get(&pool, user, project_id)
            .await
            .unwrap()
            .unwrap()
            .counter_id
            .as_deref(),
        Some("123")
    );
    // Wiremock sorts mounts by priority, so add the overriding response only
    // after the scoped OAuth identity mocks have been dropped.
    Mock::given(method("GET"))
        .and(path("/management/v1/counter/123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "counter":{"id":123,"site":"shop.example","permission":"own"}
        })))
        .with_priority(1)
        .mount(&stub)
        .await;
    let unknown = read().await;
    assert_eq!(unknown.status, StatusCode::OK, "{:?}", unknown.body);
    assert!(unknown.body["visit_timeout_seconds"].is_null());
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn creative_approval_and_materials_share_calendar_identity(pool: PgPool) {
    use chrono::{Datelike, Duration};
    let app = app(pool, true);
    let cookie = register(&app, "creative-approval@example.com").await;
    let project = new_project(&app, &cookie).await;
    let c = Some(cookie.as_str());
    let root = format!("/api/projects/{project}");
    let read = async |url: &str| {
        let response = call(&app, "GET", url, c, None, None).await;
        assert_eq!(response.status, StatusCode::OK, "{:?}", response.body);
        response.body
    };
    let product = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({"name":"Пушинка"})),
        None,
    )
    .await;
    assert_eq!(product.status, StatusCode::CREATED);
    let product = product.body["id"].as_str().unwrap();
    let base = format!("{root}/products/{product}/implementation");
    let company = format!("{root}/implementation");
    let creative = format!("{base}/message/creative");
    let company_creative = format!("{company}/message/creative");
    let plan = format!("{base}/plan/materials");
    let today = chrono::Utc::now().date_naive();
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let date = |days| (monday + Duration::days(days)).to_string();
    let old = call(&app,"POST",&format!("{root}/calendar/events"),c,Some(json!({"title":"Старая статья","date":date(0),"type":"content","product_ids":[product],"format":"Блог / SEO-статья · Tilda Потоки / Дзен / MAX","tool":"articles_cases","details":"Ранее сохранённый текст"})),None).await;
    assert_eq!(old.status, StatusCode::CREATED);
    let old_id = &old.body["id"];
    let segment = call(
        &app,
        "POST",
        &format!("{root}/segments"),
        c,
        Some(json!({"name":"Покупатели подарков","unified":"Семьи, выбирающие подарок"})),
        None,
    )
    .await;
    assert_eq!(segment.status, StatusCode::CREATED, "{:?}", segment.body);
    let segment = &segment.body["id"];
    let jtbd = call(&app, "POST", &format!("{root}/products/{product}/jtbd"), c,
        Some(json!({"situation":"Выбирает подарок","desired_action":"Заказать модель","result":"Подарить близким"})), None).await;
    assert_eq!(jtbd.status, StatusCode::CREATED, "{:?}", jtbd.body);
    let jtbd_updated = call(&app, "PATCH", &format!("{root}/jtbd/{}", jtbd.body["id"].as_str().unwrap()), c,
        Some(json!({"situation":"Выбирает подарок","desired_action":"Заказать модель","result":"Подарить близким"})), Some(&jtbd.body["version"].to_string())).await;
    assert_eq!(
        jtbd_updated.status,
        StatusCode::OK,
        "{:?}",
        jtbd_updated.body
    );
    let jtbd = &jtbd.body["id"];
    let goal = call(
        &app,
        "PUT",
        &format!("{root}/products/{product}/goal"),
        c,
        Some(json!({"metric":"sales","mode":"range","start":date(0),"end":date(6),"target":"10"})),
        Some("0"),
    )
    .await;
    assert_eq!(goal.status, StatusCode::OK, "{:?}", goal.body);
    let draft = read(&creative).await;
    assert!(draft["approved"].is_null());
    let content = json!({"headline":"Пушинка", "description":"Белая коза", "call_to_action":"Выбрать", "media_kind":"video", "media_url":"https://shop.example/video.mp4", "landing_url":"https://shop.example/pushinka"});
    let approval = json!({"source_revision":draft["source_revision"],"content":content});
    let approved = call(&app, "PUT", &creative, c, Some(approval.clone()), None).await;
    assert_eq!(approved.status, StatusCode::OK, "{:?}", approved.body);
    let version = &approved.body["approved"]["id"];
    assert_eq!(approved.body["approved"]["stale"], false);
    assert_eq!(read(&format!("{base}/message")).await["status"], "ready");
    let retry = call(&app, "PUT", &creative, c, Some(approval), None).await;
    assert_eq!(retry.status, StatusCode::OK);
    assert_eq!(retry.body["approved"]["id"], version.clone());
    assert!(read(&company_creative).await["approved"].is_null());
    let company_draft = read(&company_creative).await;
    let company_approval = call(
        &app,
        "PUT",
        &company_creative,
        c,
        Some(json!({"source_revision": company_draft["source_revision"],"content": content})),
        None,
    )
    .await;
    assert_eq!(company_approval.status, StatusCode::OK);
    let company_version = &company_approval.body["approved"]["id"];
    let mut last = read(&plan).await;
    assert_eq!(last["historical"][0]["id"], old_id.clone());
    let mut ids = Vec::new();
    for (index, (row, platform)) in [
        ("short_video", "rutube_shorts"),
        ("short_video", "tiktok"),
        ("case", "max"),
        ("article", "tilda_blog"),
        ("article", "dzen"),
        ("article", "telegram"),
        ("paid_search", "yandex_search"),
        ("paid_search", "yandex_rsya"),
    ]
    .into_iter()
    .enumerate()
    {
        let id = uuid::Uuid::new_v4();
        let mut body = json!({"id":id,"creative_id":version,"date":date(index as i64 % 7),"content":{"row":row,"platform":platform,"headline":format!("Версия {index}"),"description":"Ручной текст","call_to_action":"Выбрать","media_kind":"video","media_url":"https://shop.example/video.mp4","landing_url":"https://shop.example/pushinka"}});
        if index < 2 {
            body["content"]["context"] = json!({"segment_id":segment,"jtbd_id":jtbd,
                "audience":if index == 0 { "new_audience" } else { "viewed_without_order" },
                "objective":if index == 0 { "learn" } else { "order" }});
        }
        let response = call(&app, "PUT", &plan, c, Some(body), None).await;
        assert_eq!(response.status, StatusCode::OK, "{:?}", response.body);
        ids.push(id);
        last = response.body;
    }
    assert_eq!(last["materials"].as_array().unwrap().len(), 8);
    assert_eq!(
        read(&format!("{company}/plan/materials")).await["materials"],
        json!([])
    );
    let reloaded = read(&plan).await;
    let version_row = |data: &Value, id: uuid::Uuid| {
        data["materials"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == json!(id))
            .unwrap()
            .clone()
    };
    let first = version_row(&reloaded, ids[0]);
    let second = version_row(&reloaded, ids[1]);
    assert_eq!(first["recommended_stage"], "discover");
    assert_eq!(second["recommended_stage"], "consider");
    assert_eq!(
        first["content"]["media_url"],
        second["content"]["media_url"]
    );
    assert!(version_row(&reloaded, ids[2])["recommended_stage"].is_null());
    let mut body = json!({"id":ids[0],"creative_id":version,"date":date(4),"content":last["materials"].as_array().unwrap().iter().find(|item| item["id"]==json!(ids[0])).unwrap()["content"]});
    let material = last["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == json!(ids[0]))
        .unwrap();
    body["revision"] = material["revision"].clone();
    body["content"]["stage"] = json!("return");
    let mut wrong_context = body.clone();
    wrong_context["content"]["context"]["jtbd_id"] = json!(uuid::Uuid::new_v4());
    assert_eq!(
        call(&app, "PUT", &plan, c, Some(wrong_context), None)
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let mut wrong = body.clone();
    wrong["creative_id"] = company_version.clone();
    assert_eq!(
        call(&app, "PUT", &plan, c, Some(wrong), None).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let moved = call(&app, "PUT", &plan, c, Some(body.clone()), None).await;
    assert_eq!(moved.status, StatusCode::OK, "{:?}", moved.body);
    assert_eq!(moved.body["materials"].as_array().unwrap().len(), 8);
    assert_eq!(
        call(&app, "PUT", &plan, c, Some(body), None).await.status,
        StatusCode::CONFLICT
    );
    let reloaded = read(&plan).await;
    let changed = version_row(&reloaded, ids[0]);
    assert_eq!(changed["content"]["stage"], "return");
    assert_eq!(changed["recommended_stage"], "discover");
    assert_eq!(
        changed["content"]["media_url"],
        first["content"]["media_url"]
    );
    assert_eq!(version_row(&reloaded, ids[1]), second);
    let view = read(&format!("{base}/plan/visualization?week={}", date(0))).await;
    let days = view["days"].as_array().unwrap();
    let publications = days
        .iter()
        .flat_map(|day| day["publications"].as_array().into_iter().flatten())
        .collect::<Vec<_>>();
    assert_eq!(publications.len(), 7);
    assert_eq!(
        publications
            .iter()
            .find(|item| item["id"] == json!(ids[0]))
            .unwrap()["date"],
        date(4)
    );
    assert_eq!(
        days.iter()
            .flat_map(|day| day["prepared_ads"].as_array().into_iter().flatten())
            .count(),
        2
    );
    let calendar = read(&format!("{root}/calendar?scope=all&date={}", date(0))).await;
    assert_eq!(
        calendar["creative_material_ids"].as_array().unwrap().len(),
        8
    );
    let historical = &moved.body["historical"][0];
    let compatible: std::collections::BTreeSet<_> = historical["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|option| option["platform"].as_str().unwrap())
        .collect();
    assert_eq!(
        compatible,
        ["dzen", "max", "tilda_blog"].into_iter().collect()
    );
    let bind_body = json!({"id":old_id,"creative_id":version,"revision": historical["revision"],"bind_existing":true,"date":date(0),"content":{"row":"article","platform":"tilda_blog","headline":"Старая статья","description":"Ранее сохранённый текст","call_to_action":"Выбрать","media_kind":"photo","media_url":"https://shop.example/article.png","landing_url":"https://shop.example/pushinka"}});
    for (row, platform) in [
        ("short_video", "rutube_shorts"),
        ("article", "telegram"),
        ("paid_search", "yandex_search"),
    ] {
        let mut wrong = bind_body.clone();
        wrong["content"]["row"] = json!(row);
        wrong["content"]["platform"] = json!(platform);
        assert_eq!(
            call(&app, "PUT", &plan, c, Some(wrong), None).await.status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    let mut wrong = bind_body.clone();
    wrong["date"] = json!(date(1));
    assert_eq!(
        call(&app, "PUT", &plan, c, Some(wrong), None).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let bind = call(&app, "PUT", &plan, c, Some(bind_body.clone()), None).await;
    assert_eq!(bind.status, StatusCode::OK, "{:?}", bind.body);
    assert_eq!(bind.body["materials"].as_array().unwrap().len(), 9);
    assert_eq!(bind.body["historical"], json!([]));
    let linked = bind.body["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == old_id.clone())
        .unwrap();
    let mut unchanged = bind_body.clone();
    unchanged["bind_existing"] = json!(false);
    unchanged["revision"] = linked["revision"].clone();
    assert_eq!(
        call(&app, "PUT", &plan, c, Some(unchanged), None)
            .await
            .status,
        StatusCode::OK
    );
    let updated_viz = read(&format!("{base}/plan/visualization?week={}", date(0))).await;
    let original = updated_viz["days"][0]["publications"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == old_id.clone())
        .unwrap();
    assert_eq!(
        original["format"],
        "Блог / SEO-статья · Tilda Потоки / Дзен / MAX"
    );
    let activity = call(
        &app,
        "POST",
        &format!("{base}/plan/activities"),
        c,
        Some(json!({"row":"paid_search","topic":"search_ad"})),
        None,
    )
    .await;
    assert_eq!(activity.status, StatusCode::CREATED, "{:?}", activity.body);
    let export = read(&format!("{root}/export/gates/implementation")).await;
    let table = |name| {
        export["content"]
            .as_array()
            .unwrap()
            .iter()
            .find(|table| table["table"] == name)
            .unwrap()["rows"]
            .as_array()
            .unwrap()
    };
    assert_eq!(table("implementation_creative_versions").len(), 2);
    assert_eq!(table("calendar_creative_materials").len(), 9);
    assert_eq!(
        table("content_plan_creative_links")[0]["activity_id"],
        activity.body["id"]
    );
    assert_eq!(
        table("content_plan_creative_links")[0]["creative_id"],
        version.clone()
    );
    let new_version = call(&app,"PUT",&creative,c,Some(json!({"expected_version":version,"source_revision":draft["source_revision"],"content":{"headline":"Пушинка новая","description":"Белая коза","call_to_action":"Выбрать","media_kind":"video","media_url":"https://shop.example/video.mp4","landing_url":"https://shop.example/pushinka"}})),None).await;
    assert_eq!(new_version.status, StatusCode::OK, "{:?}", new_version.body);
    let stale = read(&plan).await;
    assert!(
        stale["materials"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["stale"] == true)
    );
    assert!(
        stale["materials"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["content"]["description"] == "Ручной текст")
    );
    let offer = call(
        &app,
        "POST",
        &format!("{root}/products/{product}/offers"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(offer.status, StatusCode::CREATED);
    let offer_id = offer.body["id"].as_str().unwrap();
    let change = call(
        &app,
        "PATCH",
        &format!("{root}/product-offers/{offer_id}"),
        c,
        Some(json!({"unified":"Новое предложение","rational":"Новая выгода"})),
        Some("1"),
    )
    .await;
    assert_eq!(change.status, StatusCode::OK, "{:?}", change.body);
    assert_eq!(read(&creative).await["approved"]["stale"], true);
    assert_eq!(read(&company_creative).await["approved"]["stale"], false);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn customer_lifecycle_scoped_research_and_conflicts(pool: PgPool) {
    let app = app(pool, true);
    let owner = register(&app, "lifecycle-owner@example.com").await;
    let other = register(&app, "lifecycle-other@example.com").await;
    let project = new_project(&app, &owner).await;
    let c = Some(owner.as_str());
    let base = format!("/api/projects/{project}");
    let segment = call(
        &app,
        "POST",
        &format!("{base}/segments"),
        c,
        Some(json!({"name":"Seasonal gifts"})),
        None,
    )
    .await;
    assert_eq!(segment.status, StatusCode::CREATED);
    let product = call(
        &app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(json!({"name":"Gift"})),
        None,
    )
    .await;
    assert_eq!(product.status, StatusCode::CREATED);
    let company_uri = format!("{base}/customer-lifecycle");
    let product_uri = format!(
        "{company_uri}?product_id={}",
        product.body["id"].as_str().unwrap()
    );
    let payload = json!({
        "segment_id":segment.body["id"],"jtbd_id":null,"trigger":"Holiday","source":"Interview","source_date":"2026-01-01",
        "kind":"hypothesis","confidence":"low","need_to_purchase":{"min":1,"max":10},"contact_to_purchase":null,
        "accelerators":"Delivery","barriers":"Price","season_or_deadline":"Holiday","actions":[],
        "cohort_start":"2026-01-01","cohort_end":"2026-01-10","horizon_days":90,
        "forecast":{"expected_orders":"2","expected_net_revenue_per_order":"1000","expected_contribution_per_order":"400","acquisition_cost":"100","followup_cost":"50","source":"Assumption","source_date":"2026-01-01","confidence":"low"}
    });
    let saved = call(
        &app,
        "PUT",
        &company_uri,
        c,
        Some(payload.clone()),
        Some("0"),
    )
    .await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    let entry = &saved.body["entries"][0];
    assert_eq!(entry["version"], 1);
    assert_eq!(entry["measurements"], json!([]));
    assert_eq!(entry["forecast"]["expected_revenue"], "2000");
    assert_eq!(entry["forecast"]["expected_contribution"], "650");
    assert_eq!(
        call(
            &app,
            "PUT",
            &company_uri,
            c,
            Some(payload.clone()),
            Some("0")
        )
        .await
        .status,
        StatusCode::CONFLICT
    );
    assert_eq!(
        call(&app, "GET", &product_uri, c, None, None).await.body["entries"],
        json!([])
    );
    let saved = call(
        &app,
        "PUT",
        &product_uri,
        c,
        Some(payload.clone()),
        Some("0"),
    )
    .await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    let mut invalid = payload.clone();
    invalid["segment_id"] = json!(uuid::Uuid::nil());
    assert_eq!(
        call(&app, "PUT", &product_uri, c, Some(invalid), Some("0"))
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        call(&app, "GET", &company_uri, Some(other.as_str()), None, None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}
