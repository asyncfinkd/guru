//! docs/domain/01-gates-0-2.md «Gate 2 · Step editor» and «Связанные настройки»: the project's own step layout of a
//! company service (`traffic_step_layouts`), its field values and how marks and statuses follow it.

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
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Res {
        status,
        cookie,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

async fn setup(app: &Router, email: &str) -> (String, String) {
    let r = call(
        app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": email, "name": "Тест Тестов", "password": "очень-длинный-пароль"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let cookie = r.cookie.unwrap();
    let r = call(
        app,
        "POST",
        "/api/projects",
        Some(&cookie),
        Some(json!({"name": "Пиццерия"})),
    )
    .await;
    let project = r.body["id"].as_str().unwrap().to_owned();
    (cookie, project)
}

fn service<'a>(body: &'a Value, id: &str) -> &'a Value {
    body["services"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == id)
        .unwrap()
}

fn ids(s: &Value) -> Vec<String> {
    s["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|x| x["steps"].as_array().unwrap())
        .map(|x| x["id"].as_str().unwrap().to_owned())
        .collect()
}

const CUSTOM: &str = "custom_0123456789abcdef0123456789abcdef";
const FIELD: &str = "field_0123456789abcdef0123456789abcdef";

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_step_editor(pool: PgPool) {
    let app = app(pool);
    let (cookie, project) = setup(&app, "owner@example.com").await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/traffic-readiness");

    // Without a saved layout: the template, «Изменить» on the catalogue services only.
    let r = call(&app, "GET", &base, c, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let tg = service(&r.body, "company-telegram-ads");
    assert_eq!(tg["editable"], true);
    assert_eq!(
        tg["layout"]["groups"][0]["steps"],
        json!(["auth", "channels", "ad", "payment"])
    );
    assert_eq!(service(&r.body, "company-yandex-direct")["editable"], false);
    assert!(service(&r.body, "company-yandex-direct")["layout"].is_null());
    assert_eq!(
        service(&r.body, "company-leads")["sections"][0]["steps"][0]["system_fields"],
        json!(["CRM из Gate 0"])
    );
    // «Связанные настройки».
    assert_eq!(
        r.body["related"]["company-leads"].as_array().unwrap().len(),
        8
    );
    assert_eq!(
        r.body["related"]["company-telegram-ads"][0]["title"],
        "Telegram Ads · рекламный кабинет"
    );
    assert_eq!(
        r.body["related"]["company-telegram-ads"][0]["source_gate"],
        "starting-point"
    );
    assert_eq!(
        r.body["related"]["company-safety"][1]["source_gate"],
        "analytics"
    );
    assert_eq!(
        r.body["related"]["company-domain"][0]["replaced_by"],
        "Домен и HTTPS"
    );

    // Mark «channels», then delete it and add a step with a field: the mark goes with the step.
    let step = |s: &str| format!("{base}/services/company-telegram-ads/steps/{s}");
    let r = call(
        &app,
        "PUT",
        &step("channels"),
        c,
        Some(json!({"result": "done"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(service(&r.body, "company-telegram-ads")["done"], 1);
    let mut layout = service(&r.body, "company-telegram-ads")["layout"].clone();
    layout["groups"][0]["steps"] = json!(["auth", "ad", "payment", CUSTOM]);
    layout["added"] = json!([CUSTOM]);
    layout["edits"] = json!({
        CUSTOM: {"what": "Проверьте модерацию", "where": "", "check": "", "troubleshooting": "",
            "reconciliation": "", "source_url": "", "fields": [{"id": FIELD, "label": " ", "kind": "digits"}]},
        "auth": {"what": "Войдите в кабинет", "where": "Новый путь", "check": "Кабинет открыт.",
            "troubleshooting": "", "reconciliation": "", "source_url": "https://ads.telegram.org/faq", "fields": []}
    });
    let put_layout = format!("{base}/services/company-telegram-ads/layout");
    let r = call(
        &app,
        "PUT",
        &put_layout,
        c,
        Some(json!({"layout": layout.clone()})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let tg = service(&r.body, "company-telegram-ads");
    assert_eq!(ids(tg), ["auth", "ad", "payment", CUSTOM]);
    assert_eq!(tg["done"], 0);
    assert_eq!(tg["total"], 4);
    assert_eq!(tg["status"], "not_started");
    let steps = &tg["sections"][0]["steps"];
    assert_eq!(steps[0]["title"], "");
    assert_eq!(steps[0]["what"], "Войдите в кабинет");
    assert_eq!(steps[0]["where"], "Новый путь");
    assert_eq!(steps[3]["custom"], true);
    assert_eq!(steps[3]["fields"][0]["label"], "Поле");
    assert_eq!(steps[3]["fields"][0]["kind"], "digits");
    // The deleted step cannot be marked; the added one can.
    let r = call(
        &app,
        "PUT",
        &step("channels"),
        c,
        Some(json!({"result": "done"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &step(CUSTOM),
        c,
        Some(json!({"result": "done"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(service(&r.body, "company-telegram-ads")["done"], 1);
    assert_eq!(
        service(&r.body, "company-telegram-ads")["status"],
        "in_progress"
    );
    let r = call(
        &app,
        "PUT",
        &step(CUSTOM),
        c,
        Some(json!({"result": "failed"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // A field value; an unknown field is 404.
    let field = format!("{}/fields/{FIELD}", step(CUSTOM));
    let r = call(&app, "PUT", &field, c, Some(json!({"value": "42"}))).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        service(&r.body, "company-telegram-ads")["sections"][0]["steps"][3]["fields"][0]["value"],
        "42"
    );
    let r = call(
        &app,
        "PUT",
        &format!(
            "{}/fields/field_ffffffffffffffffffffffffffffffff",
            step(CUSTOM)
        ),
        c,
        Some(json!({"value": "1"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Delete the added step, then bring it back with its mark and value («Отменить»).
    let mut without = layout.clone();
    without["groups"][0]["steps"] = json!(["auth", "ad", "payment"]);
    let r = call(
        &app,
        "PUT",
        &put_layout,
        c,
        Some(json!({"layout": without})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(service(&r.body, "company-telegram-ads")["total"], 3);
    assert_eq!(service(&r.body, "company-telegram-ads")["done"], 0);
    let r = call(
        &app,
        "PUT",
        &put_layout,
        c,
        Some(json!({"layout": layout, "restore": {"step_id": CUSTOM, "result": "done", "values": {FIELD: "42"}}})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let tg = service(&r.body, "company-telegram-ads");
    assert_eq!(tg["done"], 1);
    assert_eq!(tg["sections"][0]["steps"][3]["fields"][0]["value"], "42");

    // Validation: empty «Что сделать», unknown steps, a service without «Изменить».
    let mut bad = service(&r.body, "company-telegram-ads")["layout"].clone();
    bad["edits"]["ad"] = json!({"what": " ", "where": "", "check": "", "troubleshooting": "",
        "reconciliation": "", "source_url": "", "fields": []});
    let r = call(&app, "PUT", &put_layout, c, Some(json!({"layout": bad}))).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &put_layout,
        c,
        Some(json!({"layout": {"groups": [{"title": "", "steps": ["nope"]}], "edits": {}, "added": [], "template_ids": []}})),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/services/company-yandex-direct/layout"),
        c,
        Some(json!({"layout": {"groups": [], "edits": {}, "added": [], "template_ids": []}})),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Sectioned GA4: emptying a group hides its section; the service counts the remaining steps.
    let r = call(&app, "GET", &base, c, None).await;
    let mut ga4 = service(&r.body, "company-ga4")["layout"].clone();
    ga4["groups"][1]["steps"] = json!([]);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/services/company-ga4/layout"),
        c,
        Some(json!({"layout": ga4})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let g = service(&r.body, "company-ga4");
    assert_eq!(g["sections"].as_array().unwrap().len(), 1);
    assert_eq!(g["total"], 3);
    assert_eq!(g["layout"]["groups"].as_array().unwrap().len(), 2);

    // Another user sees nothing.
    let (other, _) = setup(&app, "other@example.com").await;
    let r = call(
        &app,
        "PUT",
        &put_layout,
        Some(&other),
        Some(json!({"layout": without_any()})),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

fn without_any() -> Value {
    json!({"groups": [{"title": "", "steps": ["auth"]}], "edits": {}, "added": [], "template_ids": []})
}
