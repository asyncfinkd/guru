//! docs/domain/01-gates-0-2.md «Спрос, ценность, позиционирование · Продукт/Услуга» → «Принадлежность»,
//! «→ На страницу», «Не релевантна», «Новая из импорта»: «Семантика и спрос» ↔ «Семантика страницы».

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

/// A user with a project: (cookie, `/api/projects/{id}`).
async fn setup(app: &Router) -> (String, String) {
    let r = call(
        app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "owner@example.com", "name": "Тест Тестов", "password": "очень-длинный-пароль"})),
        None,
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
        None,
    )
    .await;
    let project = r.body["id"].as_str().unwrap().to_owned();
    (cookie, format!("/api/projects/{project}"))
}

async fn product(app: &Router, c: Option<&str>, base: &str, body: Value) -> String {
    let r = call(
        app,
        "POST",
        &format!("{base}/products"),
        c,
        Some(body),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    r.body["id"].as_str().unwrap().to_owned()
}

fn phrase<'a>(body: &'a Value, key: &str) -> &'a Value {
    body["phrases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["key"] == key)
        .unwrap_or_else(|| panic!("{key} not in {body:?}"))
}

fn page_keywords(audit: &Value, page: &str) -> Vec<Value> {
    audit["semantics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["page"] == page)
        .map(|p| p["keywords"].as_array().unwrap().clone())
        .unwrap_or_default()
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn demand_and_page_semantics_stay_in_sync(pool: PgPool) {
    let app = app(pool);
    let (cookie, base) = setup(&app).await;
    let c = Some(cookie.as_str());
    let audit = format!("{base}/site-audit");

    // Without a type the page is not decided; with one but no content the page is missing.
    let untyped = product(&app, c, &base, json!({"name": "Набор"})).await;
    let r = call(
        &app,
        "GET",
        &format!("{base}/products/{untyped}/demand"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        (&r.body["page_target"], &r.body["page_blocked"]),
        (&Value::Null, &json!("no_type"))
    );

    let p = product(
        &app,
        c,
        &base,
        json!({"name": "Маргарита", "continuum": "pure_product"}),
    )
    .await;
    let demand = format!("{base}/products/{p}/demand");
    let r = call(&app, "GET", &demand, c, None, None).await;
    assert_eq!(r.body["page_blocked"], "no_page");
    let r = call(
        &app,
        "POST",
        &format!("{audit}/product-pages/{p}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &demand, c, None, None).await;
    assert_eq!(
        (&r.body["page_target"], &r.body["page_blocked"]),
        (&json!("product_page"), &Value::Null)
    );

    // A page query is in the list as «Семантика страницы».
    let page = format!("product:{p}");
    let r = call(
        &app,
        "PUT",
        &format!("{audit}/semantics"),
        c,
        Some(json!({"page": page, "keywords": ["пицца маргарита"]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &demand, c, None, None).await;
    let row = phrase(&r.body, "пицца маргарита");
    assert_eq!(
        (&row["on_page"], &row["membership"], &row["not_relevant"]),
        (&json!(true), &json!("page"), &json!(false))
    );

    // The metrics import adds a new phrase: «Новая из импорта», neither JTBD nor page.
    let r = call(
        &app,
        "POST",
        &format!("{demand}/import"),
        c,
        Some(json!({
            "file_name": "wordstat.csv",
            "rows": [
                ["Фраза", "Показы в месяц", "Количество запросов"],
                ["пицца на дом", "50", "5"],
                ["Пицца Маргарита", "90", "9"]
            ]
        })),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        (
            &r.body["last_import"]["matched"],
            &r.body["last_import"]["created"]
        ),
        (&json!(1), &json!(1))
    );
    let new = phrase(&r.body, "пицца на дом");
    assert_eq!(
        (&new["new_from_import"], &new["membership"], &new["on_page"]),
        (&json!(true), &json!("neither"), &json!(false))
    );
    // The page query keeps its own text and is not new.
    let known = phrase(&r.body, "пицца маргарита");
    assert_eq!(
        (&known["phrase"], &known["new_from_import"]),
        (&json!("пицца маргарита"), &json!(false))
    );
    // No keyword draft was made.
    let r = call(
        &app,
        "GET",
        &format!("{base}/products/{p}/keywords"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["keywords"], json!([]));

    // A page query without metrics of its own shows the imported ones.
    let r = call(&app, "GET", &audit, c, None, None).await;
    let kw = page_keywords(&r.body, &page);
    assert_eq!(kw[0]["metrics"], json!({"vol": "90", "query_count": "9"}));

    // «→ На страницу»: appended once, «Новая из импорта» cleared, membership «Семантика страницы».
    let to_page = format!("{demand}/phrases/to-page");
    let r = call(
        &app,
        "POST",
        &to_page,
        c,
        Some(json!({"key": "пицца на дом"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let row = phrase(&r.body, "пицца на дом");
    assert_eq!(
        (&row["on_page"], &row["membership"], &row["new_from_import"]),
        (&json!(true), &json!("page"), &json!(false))
    );
    let r = call(
        &app,
        "POST",
        &to_page,
        c,
        Some(json!({"key": "пицца на дом"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(&app, "GET", &audit, c, None, None).await;
    let values: Vec<Value> = page_keywords(&r.body, &page)
        .iter()
        .map(|k| k["value"].clone())
        .collect();
    assert_eq!(values, [json!("пицца маргарита"), json!("пицца на дом")]);
    // Not a link: the text stays editable on the page.
    assert_eq!(page_keywords(&r.body, &page)[1]["link"], Value::Null);

    // JTBD + page = «Оба».
    call(
        &app,
        "POST",
        &format!("{base}/products/{p}/jtbd"),
        c,
        None,
        None,
    )
    .await;
    let r = call(
        &app,
        "PUT",
        &format!("{demand}/assignment"),
        c,
        Some(json!({"key": "пицца на дом", "bucket": "primary"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(phrase(&r.body, "пицца на дом")["membership"], "both");

    // «Не релевантна» from the analysis shows on the page; the query stays.
    let mark = format!("{demand}/not-relevant");
    let r = call(
        &app,
        "PUT",
        &mark,
        c,
        Some(json!({"key": "пицца маргарита", "not_relevant": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(phrase(&r.body, "пицца маргарита")["not_relevant"], true);
    let r = call(&app, "GET", &audit, c, None, None).await;
    let kw = page_keywords(&r.body, &page);
    assert_eq!(kw.len(), 2);
    assert_eq!(
        (&kw[0]["not_relevant"], &kw[1]["not_relevant"]),
        (&json!(true), &json!(false))
    );
    // Not offered by «Выбрать из «Семантики и спроса»» (the page's own query is no source there anyway).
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
    // The mark is cleared from either side.
    let r = call(
        &app,
        "PUT",
        &mark,
        c,
        Some(json!({"key": "пицца маргарита", "not_relevant": false})),
        None,
    )
    .await;
    assert_eq!(phrase(&r.body, "пицца маргарита")["not_relevant"], false);
    // A phrase not in the list cannot be marked.
    let r = call(
        &app,
        "PUT",
        &mark,
        c,
        Some(json!({"key": "суши", "not_relevant": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);

    // «Не релевантна» is also the last choice of «Релевантность»; another choice clears it.
    let relevance = format!("{demand}/relevance");
    let r = call(
        &app,
        "PUT",
        &relevance,
        c,
        Some(json!({"key": "пицца на дом", "relevance": null, "not_relevant": true})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(phrase(&r.body, "пицца на дом")["not_relevant"], true);
    let r = call(
        &app,
        "PUT",
        &relevance,
        c,
        Some(json!({"key": "пицца на дом", "relevance": "high"})),
        None,
    )
    .await;
    let row = phrase(&r.body, "пицца на дом");
    assert_eq!(
        (&row["not_relevant"], &row["relevance"]),
        (&json!(false), &json!("high"))
    );

    // Unticking «Семантика страницы» takes the query off the page; the phrase stays with its metrics.
    let r = call(
        &app,
        "PUT",
        &format!("{audit}/semantics"),
        c,
        Some(
            json!({"page": page, "keywords": ["пицца маргарита", "пицца на дом", "тонкое тесто"]}),
        ),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let r = call(
        &app,
        "POST",
        &format!("{audit}/semantics/import"),
        c,
        Some(json!({"page": page, "mode": "add", "rows": [["Фраза", "Показы в месяц"], ["тонкое тесто", "33"]]})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let from_page = format!("{demand}/phrases/from-page");
    let r = call(
        &app,
        "POST",
        &from_page,
        c,
        Some(json!({"key": "тонкое тесто"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let row = phrase(&r.body, "тонкое тесто");
    assert_eq!(
        (&row["on_page"], &row["stored"], &row["values"][0]),
        (&json!(false), &json!(true), &json!("33"))
    );
    let r = call(&app, "GET", &audit, c, None, None).await;
    assert!(
        !page_keywords(&r.body, &page)
            .iter()
            .any(|k| k["key"] == "тонкое тесто")
    );

    // «→ На страницу» of an untyped product is refused.
    call(
        &app,
        "POST",
        &format!("{base}/products/{untyped}/demand/phrases"),
        c,
        Some(json!({"value": "подарочный набор"})),
        None,
    )
    .await;
    let r = call(
        &app,
        "POST",
        &format!("{base}/products/{untyped}/demand/phrases/to-page"),
        c,
        Some(json!({"key": "подарочный набор"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn not_relevant_source_is_not_offered(pool: PgPool) {
    let app = app(pool);
    let (cookie, base) = setup(&app).await;
    let c = Some(cookie.as_str());
    let audit = format!("{base}/site-audit");
    let p = product(
        &app,
        c,
        &base,
        json!({"name": "Маргарита", "continuum": "pure_product"}),
    )
    .await;
    let demand = format!("{base}/products/{p}/demand");
    call(
        &app,
        "POST",
        &format!("{audit}/product-pages/{p}"),
        c,
        None,
        None,
    )
    .await;
    for value in ["пицца на дом", "пицца с грибами"] {
        call(
            &app,
            "POST",
            &format!("{demand}/phrases"),
            c,
            Some(json!({"value": value})),
            None,
        )
        .await;
        call(
            &app,
            "PUT",
            &format!("{demand}/relevance"),
            c,
            Some(json!({"key": value, "relevance": "high"})),
            None,
        )
        .await;
    }
    let page = format!("product:{p}");
    let r = call(
        &app,
        "POST",
        &format!("{audit}/semantics/pick"),
        c,
        Some(json!({"page": page, "key": "пицца на дом"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    for key in ["пицца на дом", "пицца с грибами"] {
        let r = call(
            &app,
            "PUT",
            &format!("{demand}/not-relevant"),
            c,
            Some(json!({"key": key, "not_relevant": true})),
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    }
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
    assert_eq!(r.body["offers"], json!([]));
    assert_eq!(r.body["not_relevant"], 2);
    let link = &r.body["links"][0];
    assert_eq!(
        (&link["status"], &link["not_relevant"]),
        (&json!("not_recommended"), &json!(true))
    );
    let r = call(
        &app,
        "POST",
        &format!("{audit}/semantics/pick"),
        c,
        Some(json!({"page": page, "key": "пицца с грибами"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
}

fn candidate<'a>(body: &'a Value, value: &str) -> (&'a Value, &'a Value) {
    let card = &body["card"];
    let i = card["keywords"]
        .as_array()
        .unwrap()
        .iter()
        .position(|k| k["value"] == value)
        .unwrap_or_else(|| panic!("{value} not a candidate in {card:?}"));
    (&card["keywords"][i], &card["rows"][i])
}

/// docs «Спрос, ценность, позиционирование · Продукт/Услуга» → «×» → «Кандидаты из карточки» (a service has the
/// block too).
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn remove_moves_a_phrase_to_card_candidates_with_its_data(pool: PgPool) {
    let app = app(pool);
    let (cookie, base) = setup(&app).await;
    let c = Some(cookie.as_str());
    let audit = format!("{base}/site-audit");
    let p = product(
        &app,
        c,
        &base,
        json!({"name": "Ремонт", "continuum": "pure_service"}),
    )
    .await;
    let demand = format!("{base}/products/{p}/demand");
    let r = call(
        &app,
        "POST",
        &format!("{audit}/service-pages/{p}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let page = format!("service:{p}");
    call(
        &app,
        "PUT",
        &format!("{audit}/semantics"),
        c,
        Some(json!({"page": page, "keywords": ["ремонт под ключ"]})),
        None,
    )
    .await;
    // A confirmed Gate 0 phrase.
    let r = call(
        &app,
        "POST",
        &format!("{base}/products/{p}/keywords"),
        c,
        None,
        None,
    )
    .await;
    let id = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        &app,
        "PATCH",
        &format!("{base}/keywords/{id}"),
        c,
        Some(json!({"value": "ремонт квартир"})),
        Some(&r.body["version"].to_string()),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    call(
        &app,
        "POST",
        &format!("{base}/keywords/{id}/confirm"),
        c,
        None,
        None,
    )
    .await;

    let r = call(&app, "GET", &demand, c, None, None).await;
    assert_eq!(r.body["card"]["can_generate"], false);
    assert_eq!(r.body["phrases"].as_array().unwrap().len(), 2);
    let set = |key: &'static str, metric: &'static str, value: &'static str| {
        let (app, uri) = (&app, format!("{demand}/metric"));
        async move {
            let r = call(
                app,
                "PUT",
                &uri,
                c,
                Some(json!({"key": key, "metric": metric, "value": value})),
                None,
            )
            .await;
            assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
            r
        }
    };
    set("ремонт под ключ", "vol", "70").await;
    call(
        &app,
        "PUT",
        &format!("{demand}/relevance"),
        c,
        Some(json!({"key": "ремонт под ключ", "relevance": "high"})),
        None,
    )
    .await;

    // «×»: out of the list and off the page; a card draft with the metrics and the rating.
    let to_candidates = format!("{demand}/phrases/to-candidates");
    let r = call(
        &app,
        "POST",
        &to_candidates,
        c,
        Some(json!({"key": "ремонт под ключ"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert!(
        r.body["phrases"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| x["key"] != "ремонт под ключ")
    );
    let (k, d) = candidate(&r.body, "ремонт под ключ");
    assert_eq!(k["status"], "draft");
    assert_eq!(
        (&d["origin"], &d["values"][0], &d["relevance"]),
        (&json!("analysis"), &json!("70"), &json!("high"))
    );
    assert_eq!(r.body["card"]["totals"][0]["label"], "70");
    let r = call(&app, "GET", &audit, c, None, None).await;
    assert!(page_keywords(&r.body, &page).is_empty());

    // A Gate 0 phrase leaves Gate 0 for the candidates; a metric typed there is kept.
    let r = call(
        &app,
        "POST",
        &to_candidates,
        c,
        Some(json!({"key": "ремонт квартир"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["phrases"], json!([]));
    let r = call(
        &app,
        "GET",
        &format!("{base}/products/{p}/keywords"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.body["keywords"], json!([]));
    let r = set("ремонт квартир", "query_count", "5").await;
    let (gate0_moved, d) = candidate(&r.body, "ремонт квартир");
    assert_eq!(gate0_moved["id"], json!(id));
    assert_eq!(d["values"][1], "5");

    // «Подтвердить» brings the phrase back with its data.
    let (k, _) = candidate(&r.body, "ремонт под ключ");
    let back = k["id"].as_str().unwrap().to_owned();
    call(
        &app,
        "POST",
        &format!("{base}/keywords/{back}/confirm"),
        c,
        None,
        None,
    )
    .await;
    let r = call(&app, "GET", &demand, c, None, None).await;
    let row = phrase(&r.body, "ремонт под ключ");
    assert_eq!(
        (&row["values"][0], &row["relevance"], &row["sources"]),
        (&json!("70"), &json!("high"), &json!(["card"]))
    );

    // Deleting a candidate deletes its data: typed into the analysis again it starts empty.
    let r = call(
        &app,
        "DELETE",
        &format!("{base}/keywords/{id}"),
        c,
        None,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = call(
        &app,
        "POST",
        &format!("{demand}/phrases"),
        c,
        Some(json!({"value": "ремонт квартир"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(phrase(&r.body, "ремонт квартир")["values"][1], "");

    // A parked phrase typed into the analysis again comes back with its data.
    set("ремонт квартир", "bid", "12").await;
    call(
        &app,
        "POST",
        &to_candidates,
        c,
        Some(json!({"key": "ремонт квартир"})),
        None,
    )
    .await;
    let r = call(
        &app,
        "POST",
        &format!("{demand}/phrases"),
        c,
        Some(json!({"value": "Ремонт квартир"})),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(phrase(&r.body, "ремонт квартир")["values"][4], "12");
}
