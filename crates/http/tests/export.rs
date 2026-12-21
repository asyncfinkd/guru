//! docs/domain/03-calendar-reports-tools.md «Gate header exports».

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use guru_domain::export::{NOT_EXPORTED, Scope, TABLES};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

fn app(pool: PgPool) -> Router {
    guru_http::router(guru_http::AppState {
        pool,
        integrations: Default::default(),
        config: guru_http::HttpConfig {
            allow_signup: true,
            cookie_secure: false,
            cors_origins: Vec::new(),
        },
    })
}

struct Res {
    status: StatusCode,
    cookie: Option<String>,
    disposition: Option<String>,
    body: Value,
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> Res {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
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
    let disposition = res
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Res {
        status,
        cookie,
        disposition,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

async fn register(app: &Router, email: &str) -> String {
    let r = call(
        app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": email, "name": "Тест", "password": "очень-длинный-пароль"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    r.cookie.unwrap()
}

fn table<'a>(content: &'a Value, name: &str) -> &'a Vec<Value> {
    content
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["table"] == name)
        .unwrap_or_else(|| panic!("{name} missing"))["rows"]
        .as_array()
        .unwrap()
}

/// Every table of the schema is exported or deliberately left out, and every exported table reaches its project
/// the way the mapping says.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn doc_03_gate_header_exports_cover_the_schema(pool: PgPool) {
    let tables = guru_db::export::schema_tables(&pool).await.unwrap();
    for (name, has_project_id) in &tables {
        let mapped = TABLES.iter().find(|t| t.name == name);
        match mapped {
            Some(t) => match t.scope {
                Scope::ProjectId => assert!(has_project_id, "{name}: no project_id"),
                Scope::ProjectRow | Scope::Parent { .. } => {}
            },
            None => assert!(NOT_EXPORTED.contains(&name.as_str()), "{name}: not mapped"),
        }
    }
    for t in TABLES {
        assert!(
            tables.iter().any(|(n, _)| n == t.name),
            "{}: no such table",
            t.name
        );
    }
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn doc_03_gate_header_exports_files(pool: PgPool) {
    let app = app(pool.clone());
    let cookie = register(&app, "export@example.com").await;
    let c = Some(cookie.as_str());
    let r = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name": "Кофейня Утро"})),
    )
    .await;
    let project = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Зерно"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let r = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/journal/tasks"),
        c,
        Some(json!({"section": "new", "task": "Позвонить"})),
    )
    .await;
    assert!(r.status.is_success(), "{:?}", r.body);

    // «Экспорт структуры и контента» of Reports.
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/export/gates/reports"),
        c,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.disposition.as_deref(),
        Some("attachment; filename=\"reports.json\"")
    );
    let f = &r.body;
    assert_eq!(f["format"], "guru-gate-export-v1");
    assert_eq!(f["project"]["name"], "Кофейня Утро");
    assert_eq!(
        f["gate"],
        json!({"slug": "reports", "number": 6, "title": "Отчёты и журнал выполнения"})
    );
    assert_eq!(f["structure"]["slug"], "reports");
    assert_eq!(f["structure"]["steps"].as_array().unwrap().len(), 1);
    let names: Vec<&str> = f["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["table"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "projects",
            "project_profiles",
            "categories",
            "products",
            "product_categories",
            "passport_periods",
            "journal_tasks",
            "report_events",
            "report_checkpoints",
            "forecast_report_changes"
        ]
    );
    let projects = table(&f["content"], "projects");
    assert_eq!(projects.len(), 1);
    assert!(projects[0].get("organization_id").is_none());
    assert!(projects[0].get("created_by").is_none());
    assert_eq!(table(&f["content"], "products")[0]["name"], "Зерно");
    assert_eq!(
        table(&f["content"], "journal_tasks")[0]["task"],
        "Позвонить"
    );
    assert!(table(&f["content"], "report_checkpoints").is_empty());

    // Evaluation includes the business confirmation history and financial closures.
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/export/gates/evaluation"),
        c,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let content = &r.body["content"];
    assert_eq!(content.as_array().unwrap().len(), 18);
    assert!(table(content, "evaluation_campaign_landings").is_empty());
    assert!(table(content, "evaluation_business_leads").is_empty());
    assert!(table(content, "evaluation_business_closures").is_empty());

    // The calendar has no page (and no header) of its own; unknown gates are not found.
    for gate in ["calendar", "gate-0", "nope"] {
        let r = call(
            &app,
            "GET",
            &format!("/api/projects/{project}/export/gates/{gate}"),
            c,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{gate}");
    }

    // «Экспорт всего проекта».
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/export/project"),
        c,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.disposition.as_deref(),
        Some("attachment; filename=\"guru-project-kofeynya-utro-all.json\"")
    );
    let f = &r.body;
    assert_eq!(f["format"], "guru-project-export-v1");
    assert_eq!(f["gate_count"], 7);
    let slugs: Vec<&str> = f["gates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["gate"]["slug"].as_str().unwrap())
        .collect();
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
    assert_eq!(
        f["gates"][6]["content_tables"],
        json!([
            "journal_tasks",
            "report_events",
            "report_checkpoints",
            "forecast_report_changes"
        ])
    );
    assert_eq!(f["gates"][0]["structure"]["slug"], "starting-point");
    assert_eq!(f["content"].as_array().unwrap().len(), TABLES.len());
    assert_eq!(f["project_tables"].as_array().unwrap().len(), 6);
    assert_eq!(table(&f["content"], "journal_tasks").len(), 1);

    // Another user sees nothing.
    let other = register(&app, "other@example.com").await;
    for uri in [
        format!("/api/projects/{project}/export/project"),
        format!("/api/projects/{project}/export/gates/reports"),
    ] {
        let r = call(&app, "GET", &uri, Some(other.as_str()), None).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}");
    }
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/export/project"),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

/// The row reader: scoped by membership, child tables through their parent, omitted columns left out.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn doc_03_gate_header_exports_rows(pool: PgPool) {
    let app = app(pool.clone());
    let cookie = register(&app, "rows@example.com").await;
    let c = Some(cookie.as_str());
    let r = call(&app, "POST", "/api/projects", c, Some(json!({"name": "А"}))).await;
    let project: uuid::Uuid = r.body["id"].as_str().unwrap().parse().unwrap();
    let r = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/categories"),
        c,
        Some(json!({"name": "Кат"})),
    )
    .await;
    assert!(r.status.is_success(), "{:?}", r.body);
    let category = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "П", "primary_category_id": category})),
    )
    .await;
    assert!(r.status.is_success(), "{:?}", r.body);
    let user: (uuid::Uuid,) =
        sqlx::query_as("select id from users where email = 'rows@example.com'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let stranger = uuid::Uuid::now_v7();

    let mut tx = guru_db::export::snapshot(&pool).await.unwrap();
    use guru_db::export::{Link, rows};
    let links = rows(
        &mut tx,
        user.0,
        project,
        "product_categories",
        Link::Parent {
            column: "product_id",
            parent: "products",
        },
        &[],
    )
    .await
    .unwrap();
    assert_eq!(links.len(), 1, "{links:?}");
    assert_eq!(links[0]["category_id"], category.as_str());
    let p = rows(
        &mut tx,
        user.0,
        project,
        "projects",
        Link::ProjectRow,
        &["organization_id"],
    )
    .await
    .unwrap();
    assert_eq!(p.len(), 1);
    assert!(p[0].get("organization_id").is_none());
    assert_eq!(p[0]["name"], "А");
    let none = rows(
        &mut tx,
        stranger,
        project,
        "categories",
        Link::ProjectId,
        &[],
    )
    .await
    .unwrap();
    assert!(none.is_empty());
    assert!(
        rows(&mut tx, user.0, project, "users; --", Link::ProjectId, &[])
            .await
            .is_err()
    );
    tx.commit().await.unwrap();
}
