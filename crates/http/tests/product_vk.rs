//! docs/domain/02-gates-3-5.md «Таргет · VK Реклама · Продукт/Услуга»: the paid-social workspace (stages, inheritance,
//! formats, creative cards, launch) and the «Таргет · VK Реклама» campaign card.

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
        Some(json!({"name": "Пиццерия"})),
        None,
    )
    .await;
    let project = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Маргарита"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let product = r.body["id"].as_str().unwrap().to_owned();
    (cookie, project, product)
}

fn stage<'a>(body: &'a Value, id: &str) -> &'a Value {
    body["workspace"]["stages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["stage"] == id)
        .unwrap()
}

fn field<'a>(body: &'a Value, st: &str, f: &str) -> &'a Value {
    stage(body, st)["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["field"] == f)
        .unwrap()
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_vk_ads(pool: PgPool) {
    let app = app(pool);
    let (cookie, project, product) = setup(&app, "owner@example.com").await;
    let c = Some(cookie.as_str());
    let base = format!("/api/projects/{project}/products/{product}/implementation/vk");
    let put = |path: &str, body: Value| {
        let app = app.clone();
        let uri = format!("{base}{path}");
        async move { call(&app, "PUT", &uri, c, Some(body), None).await }
    };

    // Nothing yet: the product name is inherited, so «Цель и объект продвижения» is «В работе».
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let b = &r.body;
    assert_eq!(b["row_status"], "not_started");
    assert_eq!(b["context"]["product"], "Маргарита");
    assert_eq!(b["context"]["segment"], "");
    assert_eq!(b["workspace"]["stages"].as_array().unwrap().len(), 9);
    assert_eq!(b["workspace"]["ready_stages"], 0);
    assert_eq!(b["workspace"]["total_stages"], 9);
    assert_eq!(stage(b, "goal")["status"], "in_progress");
    assert_eq!(stage(b, "launch")["stage_override"], Value::Null);
    assert_eq!(stage(b, "goal")["stage_override"], "auto");
    assert_eq!(field(b, "goal", "promotion_object")["value"], "Маргарита");
    assert_eq!(field(b, "goal", "promotion_object")["origin"], "product");
    assert_eq!(
        field(b, "audience", "gender")["choices"],
        json!(["any", "female", "male"])
    );
    assert_eq!(b["workspace"]["formats"].as_array().unwrap().len(), 5);
    assert_eq!(b["workspace"]["facts"]["planned"], 0);
    assert_eq!(b["workspace"]["creatives"], json!([]));
    assert_eq!(b["workspace"]["ideas"], json!([]));
    let t = &b["target"];
    assert_eq!(t["status"], "not_started");
    assert_eq!(t["default_name"], "Media · VK Ads · Таргет · Маргарита");
    assert_eq!(t["default_objective"], Value::Null);
    assert_eq!(t["targeting"].as_array().unwrap().len(), 9);

    // The campaign card: the creative alone makes it «В работе»; its values flow into the stages.
    let r = put(
        "/target/field",
        json!({"field": "creative", "value": "баннер"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["target"]["status"], "in_progress");
    assert_eq!(r.body["row_status"], "in_progress");
    for (f, v) in [
        ("objective", "Охват"),
        ("gender", "female"),
        ("budget", "5000"),
        ("site_visitors", "посетители сайта"),
    ] {
        let r = put("/target/field", json!({"field": f, "value": v})).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
    let r = call(&app, "GET", &base, c, None, None).await;
    let b = &r.body;
    assert_eq!(field(b, "goal", "campaign_goal")["value"], "Охват");
    assert_eq!(field(b, "goal", "campaign_goal")["origin"], "campaign");
    assert_eq!(field(b, "audience", "gender")["value"], "female");
    assert_eq!(
        field(b, "audience", "retargeting")["value"],
        "посетители сайта"
    );
    assert_eq!(field(b, "budget", "budget")["value"], "5000");
    let r = put(
        "/target/field",
        json!({"field": "decision", "value": "maybe"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = put(
        "/target/field",
        json!({"field": "jtbd", "value": "primary"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = put(
        "/target/segment",
        json!({"segment_id": "00000000-0000-7000-8000-000000000000"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = put("/target/segment", json!({"segment_id": null})).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);

    // Gate 0 sources: a chosen segment and an offer with its CTA.
    let seg = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/segments"),
        c,
        Some(json!({})),
        None,
    )
    .await;
    let seg = seg.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/segments/{seg}"),
        c,
        Some(json!({"unified": "Семьи с детьми"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let offer = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products/{product}/offers"),
        c,
        None,
        None,
    )
    .await;
    let offer = offer.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("/api/projects/{project}/product-offers/{offer}"),
        c,
        Some(json!({"unified": "Вторая пицца в подарок", "cta_primary": "Заказать"})),
        Some("1"),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &base, c, None, None).await;
    let b = &r.body;
    assert_eq!(b["context"]["segment"], "Семьи с детьми");
    assert_eq!(b["context"]["offer"], "Вторая пицца в подарок");
    assert_eq!(b["context"]["action"], "Заказать");
    assert_eq!(field(b, "audience", "segment_ref")["value"], seg);
    assert_eq!(
        field(b, "audience", "segment_ref")["origin"],
        "source_product"
    );
    assert_eq!(field(b, "goal", "target_action")["value"], "Заказать");
    assert_eq!(
        field(b, "creative", "cta_ref")["value"],
        format!("{offer}::primary")
    );
    assert_eq!(
        field(b, "creative", "cta_ref")["options"][0]["role"],
        "primary"
    );
    assert_eq!(b["target"]["default_objective"], "Вторая пицца в подарок");

    // Stage values: choices, sources and the launch refuse what is not allowed.
    for (f, v) in [
        ("gender", "Мужской"),
        ("segment_ref", "gone"),
        ("budget", "много"),
        ("period_start", "2026-02-30"),
        ("policy_checked", "yes"),
        ("creative_card_id", "nope"),
        ("launch_status", "ready"),
    ] {
        let r = put("/field", json!({"field": f, "value": v})).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{f}");
    }
    let r = put("/launch", json!({"launched": false})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = put(
        "/stage-status",
        json!({"stage": "launch", "value": "problem"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = put(
        "/stage-status",
        json!({"stage": "placements", "value": "not_required"}),
    )
    .await;
    assert_eq!(stage(&r.body, "placements")["status"], "not_required");
    assert_eq!(r.body["workspace"]["ready_stages"], 1);
    let r = put(
        "/stage-status",
        json!({"stage": "placements", "value": "auto"}),
    )
    .await;
    assert_eq!(stage(&r.body, "placements")["stage_override"], "auto");

    // «Форматы и план».
    let r = put("/plan", json!({"format": "image", "plan": 2})).await;
    assert_eq!(r.body["workspace"]["formats"][1]["plan"], 2);
    assert_eq!(r.body["workspace"]["formats"][1]["status"], "in_progress");
    assert_eq!(r.body["workspace"]["facts"]["planned"], 2);
    let r = put("/plan", json!({"format": "reels", "plan": 1})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // A creative card: «Готово» only when complete; then it is the only card of the stage.
    let r = call(
        &app,
        "POST",
        &format!("{base}/creatives"),
        c,
        Some(json!({})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let card = &r.body["workspace"]["creatives"][0];
    let id = card["id"].as_str().unwrap().to_owned();
    assert_eq!(card["status"], "not_started");
    assert_eq!(card["goal_fallback"], "Охват");
    assert_eq!(card["goal_origin"], "campaign");
    assert_eq!(card["offer_selected"], offer);
    let r = call(
        &app,
        "POST",
        &format!("{base}/creatives"),
        c,
        Some(json!({"idea": "x"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let edit = |f: &str, v: &str| put(&format!("/creatives/{id}"), json!({"field": f, "value": v}));
    let r = edit("status", "ready").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    for (f, v) in [
        ("format", "image"),
        ("text", "Горячая пицца за 30 минут"),
        ("headline", "Маргарита"),
        ("asset", "https://cdn.example.com/m.png"),
        ("budget", "1000"),
        ("spend", "250"),
        ("result", "3 заявки"),
        ("destination", "https://pizza.example.com/margarita"),
        ("creative_angle", "Скорость"),
    ] {
        let r = edit(f, v).await;
        assert_eq!(r.status, StatusCode::OK, "{f}: {:?}", r.body);
    }
    let r = edit("status", "ready").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let w = &r.body["workspace"];
    assert_eq!(w["creatives"][0]["ready"], true);
    assert_eq!(w["facts"]["ready"], 1);
    assert_eq!(w["facts"]["spent"], 250.0);
    assert_eq!(w["facts"]["result"], "3 заявки");
    assert_eq!(w["formats"][1]["completed"], 1);
    assert_eq!(w["formats"][1]["angles"], "Скорость");
    assert_eq!(field(&r.body, "creative", "creative_card_id")["value"], id);
    assert_eq!(
        field(&r.body, "creative", "creative_card_id")["origin"],
        "only_creative"
    );
    assert_eq!(field(&r.body, "format", "ad_format")["value"], "image");
    assert_eq!(stage(&r.body, "creative")["status"], "ready");
    assert_eq!(stage(&r.body, "format")["status"], "ready");
    let r = edit("status", "launched").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = edit("format", "reels").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Every stage before «Запуск» ready → «Готово к запуску», then the launch with its date.
    for (f, v) in [
        ("landing_url", "https://pizza.example.com/margarita"),
        ("geography", "Москва"),
        ("age", "25-45"),
        ("placement_mode", "auto"),
        ("placements", "Лента, клипы"),
        ("period_start", "2026-12-07"),
        ("period_end", "2026-12-13"),
        ("bidding_strategy", "Наименьшая цена"),
        ("optimization", "Лиды"),
        ("labeling", "erid"),
        ("policy_checked", "true"),
        ("required_checked", "true"),
        ("moderation_status", "approved"),
    ] {
        let r = put("/field", json!({"field": f, "value": v})).await;
        assert_eq!(r.status, StatusCode::OK, "{f}: {:?}", r.body);
    }
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["workspace"]["can_ready"], true, "{:?}", r.body);
    assert_eq!(r.body["workspace"]["can_launch"], false);
    assert_eq!(r.body["workspace"]["ready_stages"], 7);
    assert_eq!(r.body["row_status"], "ready");
    let r = put("/launch", json!({"launched": true})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = put("/launch", json!({"launched": false})).await;
    assert_eq!(stage(&r.body, "launch")["status"], "ready");
    let r = put(
        "/field",
        json!({"field": "launch_date", "value": "2026-12-07"}),
    )
    .await;
    assert_eq!(r.body["workspace"]["can_launch"], true);
    let r = put("/launch", json!({"launched": true})).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(stage(&r.body, "launch")["status"], "launched");
    let r = edit("status", "launched").await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["workspace"]["facts"]["launched"], 1);

    // «Аналитика и оптимизация»: CTR and CPL / CPA from the typed values.
    for (f, v) in [
        ("impressions", "2000"),
        ("clicks", "50"),
        ("leads", "4"),
        ("spend", "1000"),
        ("conclusion", "Норма"),
    ] {
        put("/field", json!({"field": f, "value": v})).await;
    }
    let r = call(&app, "GET", &base, c, None, None).await;
    assert_eq!(r.body["workspace"]["ctr"], 2.5);
    assert_eq!(r.body["workspace"]["cpl"], 250.0);
    assert_eq!(stage(&r.body, "analytics")["status"], "ready");
    assert_eq!(r.body["workspace"]["ready_stages"], 9);

    // A gone offer is flagged; removing the card clears the stage choice.
    let r = call(
        &app,
        "DELETE",
        &format!("{base}/creatives/{id}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["workspace"]["creatives"], json!([]));
    assert_eq!(field(&r.body, "creative", "creative_card_id")["value"], "");
    assert_eq!(stage(&r.body, "creative")["status"], "in_progress");
    let r = call(
        &app,
        "DELETE",
        &format!("{base}/creatives/{id}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // Another user sees nothing.
    let (other, ..) = setup(&app, "other@example.com").await;
    let r = call(&app, "GET", &base, Some(other.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = call(
        &app,
        "PUT",
        &format!("{base}/field"),
        Some(other.as_str()),
        Some(json!({"field": "age", "value": "18+"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}
