//! docs/domain/01-gates-0-2.md «Бизнес-цель · Продукт/Услуга» and «Стратегическая основа · Продукт/Услуга».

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

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_business_goal(pool: PgPool) {
    let app = app(pool);
    let (cookie, project, product) = setup(&app, "owner@example.com").await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/products/{product}/goal");

    // Nothing saved.
    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["version"], 0);
    assert_eq!(r.body["mode"], "range");
    assert_eq!(
        r.body["plan"]["missing"],
        json!(["metric", "target", "start", "end"])
    );

    // A description typed before any metric is a draft and moves to the first metric chosen.
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"description": " Заявка с сайта "})),
        Some("0"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        (
            r.body["version"].as_i64(),
            r.body["plan"]["valid"].as_bool()
        ),
        (Some(1), Some(false))
    );
    assert_eq!(r.body["description"], "Заявка с сайта");
    let r = call(&app, "PUT", &uri, c, Some(json!({})), Some("0")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["details"]["current"]["version"], 1);

    // Weekly leads: 5 per week × 6 weeks, budget 30 000.
    let body = json!({
        "metric": "leads", "mode": "weekly", "start": "2026-01-01", "weeks": "6", "budget": "30000",
        "target": "5", "description": "Заявка с сайта", "allowed_cost": "1500"
    });
    let r = call(&app, "PUT", &uri, c, Some(body), Some("1")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let plan = &r.body["plan"];
    assert_eq!(plan["valid"], true);
    assert_eq!(plan["total"], "30");
    assert_eq!(plan["end"], "2026-02-11");
    assert_eq!(plan["weeks_gap"], true);
    assert_eq!(
        plan["weeks"][2],
        json!({"from": "2026-02-05", "to": "2026-02-11"})
    );
    assert_eq!(plan["cost_per_result"], "1000");
    assert_eq!(plan["budget_need"], "45000");
    assert_eq!(r.body["details"].as_array().unwrap().len(), 1);
    assert_eq!(r.body["details"][0]["metric"], "leads");
    assert_eq!(r.body["details"][0]["weekly"], "5");

    // Switching to revenue keeps the leads values apart; a bad number is refused.
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"metric": "revenue", "mode": "range", "start": "2026-01-01", "end": "2025-12-01", "target": "1.5"})),
        Some("2"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["plan"]["errors"],
        json!([{"field": "end", "problem": "end_before_start"}])
    );
    assert_eq!(r.body["details"].as_array().unwrap().len(), 2);
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"budget": "1.005"})),
        Some("3"),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"]["details"]["field"], "budget");

    // Another user cannot see it.
    let (other, ..) = setup(&app, "other@example.com").await;
    let r = call(&app, "GET", &uri, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_strategic_foundation(pool: PgPool) {
    let app = app(pool);
    let (cookie, project, product) = setup(&app, "owner@example.com").await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/products/{product}/foundation");

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["product_name"], "Купить кофе в зёрнах");
    assert_eq!(r.body["jtbd"], json!([]));
    assert_eq!(
        r.body["name"],
        json!({"value": "Купить кофе в зёрнах", "status": "ready"})
    );
    assert_eq!(r.body["offer"]["status"], "not_started");
    assert_eq!(r.body["positioning"]["inherited"], true);
    // «Купить …» is detected as a transactional page.
    assert_eq!(r.body["intent"]["status"], "ready");
    assert!(!r.body["intent"]["value"].as_str().unwrap().contains('+'));

    // JTBD, a segment with a unified wording and an offer with wording + primary CTA.
    let j = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products/{product}/jtbd"),
        c,
        None,
        None,
    )
    .await;
    let jid = j.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/jtbd/{jid}"),
        c,
        Some(json!({"situation": "утро", "desired_action": "свежий кофе", "result": "проснуться"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let s = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/segments"),
        c,
        Some(json!({})),
        None,
    )
    .await;
    let sid = s.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/segments/{sid}"),
        c,
        Some(json!({"unified": "Офисные работники", "demographics": "25–40 лет"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let o = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products/{product}/offers"),
        c,
        None,
        None,
    )
    .await;
    let oid = o.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/product-offers/{oid}"),
        c,
        Some(json!({"unified": "Обжарка вчера", "cta_primary": "Заказать"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.body["jtbd"][0]["primary"], true);
    assert_eq!(
        r.body["jtbd"][0]["text"],
        "Когда утро, клиент хочет свежий кофе, чтобы проснуться."
    );
    assert_eq!(r.body["segments"][0]["label"], "Основной сегмент");
    assert_eq!(r.body["segments"][0]["value"], "Офисные работники");
    assert_eq!(r.body["segments"][0]["who"], "25–40 лет");
    assert_eq!(r.body["offer"]["status"], "ready");
    assert_eq!(r.body["offer"]["cta_primary"], "Заказать");
    assert_eq!(r.body["usp"]["status"], "not_started");
}

/// docs/domain/01-gates-0-2.md «Продукт/Услуга»: the selector's choice is kept per user and project.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_selection_is_remembered(pool: PgPool) {
    let app = app(pool);
    let (cookie, project, product) = setup(&app, "owner@example.com").await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/product-selection");

    let r = call(&app, "GET", &uri, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body,
        json!({"category_id": null, "uncategorized": false, "product_id": null})
    );

    let cat = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/categories"),
        c,
        Some(json!({"name": "Кофе"})),
        None,
    )
    .await;
    assert_eq!(cat.status, StatusCode::CREATED, "{:?}", cat.body);
    let cat = cat.body["id"].as_str().unwrap().to_owned();
    let chosen = json!({"category_id": cat, "uncategorized": false, "product_id": product});
    let r = call(&app, "PUT", &uri, c, Some(chosen.clone()), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(call(&app, "GET", &uri, c, None, None).await.body, chosen);

    // «Без категории».
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"uncategorized": true, "product_id": product})),
        None,
    )
    .await;
    assert_eq!(r.body["uncategorized"], true);
    assert_eq!(r.body["category_id"], Value::Null);

    // Refused: both a category and «Без категории»; another project's product.
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"category_id": cat, "uncategorized": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"]["details"]["field"], "category_id");
    let (other, _, other_product) = setup(&app, "other@example.com").await;
    let r = call(
        &app,
        "PUT",
        &uri,
        c,
        Some(json!({"product_id": other_product})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"]["details"]["field"], "product_id");

    // Each user has their own; others cannot reach the project.
    let r = call(&app, "GET", &uri, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}
