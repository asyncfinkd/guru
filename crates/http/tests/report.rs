//! docs/domain/03-calendar-reports-tools.md «Report sections (live 2.3.526)»: «История развития», «Журнал и
//! выводы», the export and the product report («Точка отсчёта» of a product).

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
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
            swagger: false,
        },
    })
}

struct Res {
    status: StatusCode,
    cookie: Option<String>,
    body: Value,
    text: String,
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
    Res {
        status,
        cookie,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        text: String::from_utf8_lossy(&bytes).into_owned(),
    }
}

/// A user with a project and one product: (cookie, project id, product id).
async fn setup(app: &Router, email: &str) -> (String, String, String) {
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
    let cookie = r.cookie.unwrap();
    let c = Some(cookie.as_str());
    let r = call(
        app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name": "Кофейня"})),
        None,
    )
    .await;
    let project = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Купить кофе в зёрнах"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let product = r.body["id"].as_str().unwrap().to_owned();
    (cookie, project, product)
}

fn kinds(report: &Value) -> Vec<String> {
    report["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn report_sections_company(pool: PgPool) {
    let app = app(pool);
    let (cookie, project, _) = setup(&app, "report@example.com").await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/report");

    // A new project: «Создание проекта» only, no tasks, no calendar, no initial goal.
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(kinds(&r.body), vec!["project_created"]);
    assert_eq!(r.body["history"][0]["source"]["kind"], "passport");
    assert_eq!(
        r.body["journal"],
        json!({"tasks": 0, "done": 0, "total": 0, "linked": 0})
    );
    assert_eq!(r.body["calendar"], json!([]));
    assert_eq!(r.body["initial_goal"], Value::Null);
    let export = r.body["export"].as_array().unwrap();
    assert_eq!(export[0][0], "Раздел");
    assert_eq!(export[1], json!(["Сведения", "Проект", "Кофейня"]));
    assert_eq!(export[2], json!(["Сведения", "Область", "Компания"]));

    // A task: created, then done → «Создана задача», «Статус задачи · …», «Завершена задача».
    let r = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/journal/tasks"),
        c,
        Some(json!({"section": "new", "task": "Запустить рекламу"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let task = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/journal/tasks/{task}/status"),
        c,
        Some(json!({"status": "ready"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    // A goal: created (no event), edited (one event per changed field), a second goal made primary.
    let goals = format!("/api/projects/{project}/goals");
    let g = call(
        &app,
        "POST",
        &goals,
        c,
        Some(json!({"description": "155 заявок", "target_value": "155"})),
        None,
    )
    .await;
    assert_eq!(g.status, StatusCode::CREATED, "{:?}", g.body);
    let goal = g.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("{goals}/{goal}"),
        c,
        Some(json!({"description": "200 заявок", "target_value": "155", "metric": "leads"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let g2 = call(
        &app,
        "POST",
        &goals,
        c,
        Some(json!({"description": "Выручка"})),
        None,
    )
    .await;
    let goal2 = g2.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "POST",
        &format!("{goals}/{goal2}/primary"),
        c,
        None,
        None,
    )
    .await;
    assert!(r.status.is_success(), "{:?}", r.body);
    // The primary goal again: nothing new.
    call(
        &app,
        "POST",
        &format!("{goals}/{goal2}/primary"),
        c,
        None,
        None,
    )
    .await;

    // A checkpoint.
    let r = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/report/baseline/checkpoints"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let mut got = kinds(&r.body);
    got.sort();
    let mut want = vec![
        "checkpoint",
        "goal_primary",
        "goal_field",
        "goal_field",
        "task_completed",
        "task_status",
        "task_created",
        "project_created",
    ];
    want.sort();
    assert_eq!(got, want, "{:?}", r.body["history"]);
    let history = r.body["history"].as_array().unwrap();
    // Newest first: the project creation is the oldest.
    assert_eq!(history.last().unwrap()["kind"], "project_created");
    let find = |kind: &str, subject: &str| {
        history
            .iter()
            .find(|e| e["kind"] == kind && (subject.is_empty() || e["subject"] == subject))
            .unwrap_or_else(|| panic!("{kind} {subject}: {history:?}"))
    };
    let created = find("task_created", "");
    assert_eq!(
        created["after"],
        json!({"kind": "note", "value": "new_task"})
    );
    assert_eq!(created["source"]["kind"], "task");
    assert_eq!(created["source"]["label"], "Запустить рекламу");
    assert_eq!(created["source"]["section"], "done");
    let status = find("task_status", "Запустить рекламу");
    assert_eq!(
        status["before"],
        json!({"kind": "task_status", "value": "not_started"})
    );
    assert_eq!(
        status["after"],
        json!({"kind": "task_status", "value": "ready"})
    );
    let description = find("goal_field", "description");
    assert_eq!(
        description["before"],
        json!({"kind": "text", "value": "155 заявок"})
    );
    assert_eq!(
        description["after"],
        json!({"kind": "text", "value": "200 заявок"})
    );
    assert_eq!(description["source"]["kind"], "goal");
    assert_eq!(description["source"]["label"], "200 заявок");
    let metric = find("goal_field", "metric");
    assert_eq!(metric["before"], Value::Null);
    assert_eq!(
        metric["after"],
        json!({"kind": "goal_metric", "value": "leads"})
    );
    let primary = find("goal_primary", "");
    assert_eq!(primary["before"]["value"], "200 заявок");
    assert_eq!(primary["after"]["value"], "Выручка");
    assert_eq!(find("checkpoint", "")["source"]["kind"], "checkpoint");
    assert_eq!(
        r.body["journal"],
        json!({"tasks": 1, "done": 1, "total": 1, "linked": 0})
    );
    // The checkpoint keeps the primary goal of that moment.
    assert_eq!(
        r.body["initial_goal"],
        json!({"description": "Выручка", "deadline": null})
    );

    // A deleted task: its events read «Источник недоступен».
    let r = call(
        &app,
        "DELETE",
        &format!("/api/projects/{project}/journal/tasks/{task}"),
        c,
        None,
        None,
    )
    .await;
    assert!(r.status.is_success(), "{:?}", r.body);
    let r = call(&app, "GET", &uri, c, None, None).await;
    let history = r.body["history"].as_array().unwrap();
    let completed = history
        .iter()
        .find(|e| e["kind"] == "task_completed")
        .unwrap();
    assert_eq!(completed["source"]["kind"], "unavailable");
    assert_eq!(completed["source"]["id"], task.as_str());

    // «Отчёт CSV».
    let r = call(&app, "GET", &format!("{uri}/export.csv"), c, None, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.text.starts_with('\u{feff}'));
    assert!(r.text.contains("Сведения,Проект,Кофейня"));
    assert!(r.text.contains("История,Создание проекта,"));

    // Members only.
    let (other, _, _) = setup(&app, "report-other@example.com").await;
    let r = call(&app, "GET", &uri, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn report_sections_product(pool: PgPool) {
    let app = app(pool);
    let (cookie, project, product) = setup(&app, "report-product@example.com").await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/report?product={product}");
    let baseline = format!("/api/projects/{project}/report/baseline?product={product}");

    // A product without data: no events, no goal, no source.
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["history"], json!([]));
    assert_eq!(r.body["export"][2][2], "Купить кофе в зёрнах");
    let r = call(&app, "GET", &baseline, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["checkpoints"], json!([]));
    assert_eq!(r.body["goal"]["description"], Value::Null);
    assert_eq!(
        r.body["goal"]["source"],
        json!({"state": "unset", "label": ""})
    );

    // The product's business goal is its «Текущая цель».
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/products/{product}/goal"),
        c,
        Some(json!({
            "metric": "leads", "mode": "range", "start": "2026-01-01", "end": "2026-03-31", "budget": "30000",
            "target": "40", "description": "Заявка с сайта"
        })),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &baseline, c, None, None).await;
    assert_eq!(r.body["goal"]["description"], "Заявка с сайта");
    assert_eq!(r.body["goal"]["metric"], "leads");
    assert_eq!(r.body["goal"]["target"], "40");
    assert_eq!(r.body["goal"]["source"]["state"], "goal");
    assert_eq!(r.body["goal"]["source"]["label"], "Заявка с сайта");

    // A product checkpoint: the product name, its goal and its Gate 2 units; the company has none.
    let r = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/report/baseline/checkpoints?product={product}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["outcome"], "recorded");
    let first = &r.body["baseline"]["checkpoints"][0];
    assert_eq!(first["name"], "Купить кофе в зёрнах");
    let readiness = first["readiness"].as_array().unwrap();
    assert!(!readiness.is_empty());
    assert!(
        readiness
            .iter()
            .all(|x| x["key"].as_str().unwrap().starts_with("product-"))
    );
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/report/baseline"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["checkpoints"], json!([]));
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(kinds(&r.body), vec!["checkpoint"]);
    assert_eq!(r.body["initial_goal"]["description"], "Заявка с сайта");
    assert_eq!(r.body["initial_goal"]["deadline"], "2026-03-31");

    // Another project's product: 404.
    let (other, other_project, _) = setup(&app, "report-product-other@example.com").await;
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{other_project}/report?product={product}"),
        Some(other.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "GET",
        &format!("/api/projects/{other_project}/report/baseline?product={product}"),
        Some(other.as_str()),
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}
