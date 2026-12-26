//! The passport fetch end to end (docs/integrations/yandex.md «Passport fetch», docs/domain/01-gates-0-2.md «Project
//! passport · Показатели проекта» → «Facts and dynamics»): opening «Показатели проекта» with connected Metrika and
//! Direct and started company periods queues one fetch per source; the worker reads the baseline, the available
//! evaluation days and the comparable pair; the rows then show both sides and the change. Yandex is a wiremock stub;
//! one fresh database per test (`sqlx::test`).

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{Duration, Utc};
use guru_integrations::secrets::{TokenCipher, aad};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, Request as WireRequest, ResponseTemplate};

const YANDEX_KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value, Option<String>) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    if method == "PUT" {
        req = req.header(header::IF_MATCH, "0");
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
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        cookie,
    )
}

fn state(pool: PgPool, stub: &str) -> guru_http::AppState {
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
            token_cipher: Some(TokenCipher::from_base64(YANDEX_KEY).unwrap()),
            web_origin: "https://web.test".into(),
        },
        config: guru_http::HttpConfig {
            allow_signup: true,
            cookie_secure: false,
            cors_origins: Vec::new(),
        },
    }
}

/// A grant bound to the project site with access confirmed (as discovery leaves it).
async fn grant(
    pool: &PgPool,
    project: Uuid,
    user: Uuid,
    source: &str,
    resource: &str,
    target: &str,
    campaigns: &[String],
) {
    let cipher = TokenCipher::from_base64(YANDEX_KEY).unwrap();
    let id = Uuid::now_v7();
    let token = format!("{source}-token");
    guru_db::oauth_accounts::replace(
        pool,
        &guru_db::oauth_accounts::NewGrant {
            id,
            project_id: project,
            source,
            connected_by: user,
            client_id: "test-client",
            account_id: "1",
            login: "owner",
            role: "CLIENT",
            representative: "",
            scopes: "",
            access_token: &cipher.seal(&token, &aad(id.as_bytes(), "access")),
            refresh_token: &cipher.seal("refresh", &aad(id.as_bytes(), "refresh")),
            expires_at: Utc::now() + Duration::hours(1),
        },
    )
    .await
    .unwrap();
    guru_db::oauth_accounts::bind_resource(
        pool,
        id,
        &guru_db::oauth_accounts::Binding {
            resource_id: resource,
            name: "Пиццерия",
            owner: "owner",
            target,
            client_login: None,
            campaigns,
            ..Default::default()
        },
    )
    .await
    .unwrap();
}

/// Metrika echoes the asked period: 100 visits and 80 users a day.
fn metrika_stat(req: &WireRequest) -> ResponseTemplate {
    let q: std::collections::HashMap<String, String> = req.url.query_pairs().into_owned().collect();
    let (d1, d2) = (q["date1"].clone(), q["date2"].clone());
    let days = (chrono::NaiveDate::parse_from_str(&d2, "%Y-%m-%d").unwrap()
        - chrono::NaiveDate::parse_from_str(&d1, "%Y-%m-%d").unwrap())
    .num_days() as f64
        + 1.0;
    ResponseTemplate::new(200).set_body_json(json!({
        "query": {"ids": [12345678], "date1": d1, "date2": d2, "metrics": ["ym:s:visits", "ym:s:users"],
            "filters": "ym:s:startURLDomain=='pizza.ru'"},
        "totals": [100.0 * days, 80.0 * days], "sampled": false, "data_lag": 60
    }))
}

/// Direct answers every period with one campaign row: 1000 impressions and 50 clicks a day before the change
/// window ends, 1200 and 60 after.
fn direct_report(req: &WireRequest) -> ResponseTemplate {
    let body: Value = serde_json::from_slice(&req.body).unwrap();
    let from = body["params"]["SelectionCriteria"]["DateFrom"]
        .as_str()
        .unwrap()
        .to_owned();
    let to = body["params"]["SelectionCriteria"]["DateTo"]
        .as_str()
        .unwrap();
    assert_eq!(body["params"]["ReportType"], "CAMPAIGN_PERFORMANCE_REPORT");
    assert_eq!(
        body["params"]["SelectionCriteria"]["Filter"][0]["Values"],
        json!(["11"])
    );
    let days = (chrono::NaiveDate::parse_from_str(to, "%Y-%m-%d").unwrap()
        - chrono::NaiveDate::parse_from_str(&from, "%Y-%m-%d").unwrap())
    .num_days()
        + 1;
    let after = from > change();
    let (shows, clicks) = if after { (1200, 60) } else { (1000, 50) };
    ResponseTemplate::new(200).set_body_string(format!(
        "CampaignId\tImpressions\tClicks\tCost\n11\t{}\t{}\t{}.50\n",
        shows * days,
        clicks * days,
        100 * days
    ))
}

fn today() -> chrono::NaiveDate {
    guru_domain::passport_metrics::control_day(Utc::now())
}

fn change() -> String {
    (today() - Duration::days(5)).format("%Y-%m-%d").to_string()
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_fetch_fills_company_rows(pool: PgPool) {
    let stub = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/management/v1/counter/12345678"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"counter": {
            "id": 12345678, "name": "Пиццерия", "site": "pizza.ru", "time_zone_name": "Europe/Moscow"}})))
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path("/stat/v1/data"))
        .respond_with(metrika_stat)
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v5/clients"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"result":{"Clients":[{"ClientId":77,"Login":"pizza-ads","Currency":"RUB","Type":"CLIENT"}]}}"#,
        ))
        .mount(&stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v501/reports"))
        .respond_with(direct_report)
        .mount(&stub)
        .await;

    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (status, _, cookie) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "passport-fetch@example.com", "name": "Тест", "password": "очень-длинный-пароль"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let cookie = cookie.unwrap();
    let c = Some(cookie.as_str());
    let (_, me, _) = call(&app, "GET", "/api/auth/me", c, None).await;
    let user: Uuid = me["id"].as_str().unwrap().parse().unwrap();
    let (_, p, _) = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name": "Пиццерия"})),
    )
    .await;
    let project: Uuid = p["id"].as_str().unwrap().parse().unwrap();
    let (status, _, _) = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        c,
        Some(json!({"niche": "пицца", "website": "https://pizza.ru", "geography": "Москва"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, sources, _) = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/yandex"),
        c,
        None,
    )
    .await;
    let target = sources["target"].as_str().unwrap().to_owned();
    let uri = format!("/api/projects/{project}/passport-metrics");

    // No source connected: the rows say so and nothing is queued.
    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    assert_eq!(m["company"]["rows"][0]["phase"], "not_connected");
    assert_eq!(m["fetching"], false);

    grant(&pool, project, user, "metrika", "12345678", &target, &[]).await;
    grant(
        &pool,
        project,
        user,
        "direct",
        "77",
        &target,
        &["11".to_owned()],
    )
    .await;

    // Connected, no periods yet: no fetch, values «Нет данных».
    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    assert_eq!(m["company"]["rows"][0]["phase"], Value::Null);
    assert_eq!(m["fetching"], false);

    // A stranger can neither read nor fetch.
    let (_, _, other) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "passport-fetch-other@example.com", "name": "Чужой", "password": "очень-длинный-пароль"})),
    )
    .await;
    let other = other.unwrap();
    let (status, _, _) = call(
        &app,
        "POST",
        &format!("{uri}/fetch"),
        Some(&other),
        Some(json!({"source": "metrika"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Webmaster is not connected here: its fetch is refused.
    let (status, _, _) = call(
        &app,
        "POST",
        &format!("{uri}/fetch"),
        c,
        Some(json!({"source": "webmaster"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    // Wordstat has no passport fetch.
    let (status, _, _) = call(
        &app,
        "POST",
        &format!("{uri}/fetch"),
        c,
        Some(json!({"source": "wordstat"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Company periods started 4 days ago: setting them queues one fetch per connected source.
    let (status, m, _) = call(
        &app,
        "PUT",
        &format!("{uri}/period"),
        c,
        Some(json!({"scope": "", "key": "change", "value": change()})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m:?}");
    assert_eq!(m["fetching"], true);
    assert_eq!(m["company"]["status"], "fetching");
    assert_eq!(m["company"]["rows"][0]["phase"], "fetching");
    let (status, again, _) = call(
        &app,
        "POST",
        &format!("{uri}/fetch"),
        c,
        Some(json!({"source": "metrika"})),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{again:?}");
    let queued: i64 = sqlx::query_scalar(
        "select count(*) from jobs where kind like 'passport_fetch_%' and status = 'queued'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(queued, 2, "one unfinished fetch per source");

    assert_eq!(worker.run_due().await.unwrap(), 2);
    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    assert_eq!(m["fetching"], false, "{m:?}");
    let company = &m["company"];
    let row = |metric: &str| {
        company["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["metric"] == metric)
            .unwrap()
            .clone()
    };
    // Evaluation: change + 1 … yesterday = 4 days; the pair is the last 4 baseline days.
    let traffic = row("traffic");
    assert_eq!(traffic["left"]["value"], 400.0, "{traffic:?}");
    assert_eq!(traffic["right"]["value"], 400.0);
    assert_eq!(traffic["change"]["n"], 4);
    assert_eq!(traffic["change"]["trend"], "same");
    assert_eq!(traffic["compare_why"], "volume");
    let clicks = row("clicks");
    assert_eq!(clicks["left"]["value"], 200.0, "{clicks:?}");
    assert_eq!(clicks["right"]["value"], 240.0);
    assert_eq!(clicks["change"]["relative"], 20.0);
    assert_eq!(row("cost")["right"]["currency"], "RUB");
    assert_eq!(row("ctr")["change"]["trend"], "same");
    assert_eq!(company["covered"], 4);
    assert_eq!(company["status"], "preliminary");
    assert_eq!(row("organic_clicks")["phase"], "not_connected");
    assert_eq!(row("target_visits")["phase"], "no_goal");

    // Stored per scope, source, role and metric; read back by the bound resource only.
    let n: i64 =
        sqlx::query_scalar("select count(*) from passport_metric_facts where project_id = $1")
            .bind(project)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        n,
        3 * 2 + 3 * 4,
        "metrika: baseline, before, after × 2; direct: × 4"
    );
    sqlx::query("update oauth_accounts set resource_id = '999' where source = 'metrika'")
        .execute(&pool)
        .await
        .unwrap();
    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    let traffic = m["company"]["rows"][0].clone();
    assert!(
        traffic["left"].is_null(),
        "another counter's facts are not shown"
    );
}

/// Webmaster answers every asked day through today − 3 (its lag): 100 shows, 10 clicks, position 5 before the
/// change; 150, 15 and 4 after it.
fn webmaster_history(req: &WireRequest) -> ResponseTemplate {
    let q: Vec<(String, String)> = req.url.query_pairs().into_owned().collect();
    let get = |k: &str| q.iter().find(|(x, _)| x == k).unwrap().1.clone();
    let indicators: Vec<String> = q
        .iter()
        .filter(|(k, _)| k == "query_indicator")
        .map(|(_, v)| v.clone())
        .collect();
    assert_eq!(
        indicators,
        ["TOTAL_SHOWS", "TOTAL_CLICKS", "AVG_SHOW_POSITION"]
    );
    assert_eq!(get("device_type_indicator"), "ALL");
    let from = chrono::NaiveDate::parse_from_str(&get("date_from"), "%Y-%m-%d").unwrap();
    let to = chrono::NaiveDate::parse_from_str(&get("date_to"), "%Y-%m-%d").unwrap();
    let last = to.min(today() - Duration::days(3));
    let (mut shows, mut clicks, mut positions) = (vec![], vec![], vec![]);
    let mut d = from;
    while d <= last {
        let after = d.format("%Y-%m-%d").to_string() > change();
        let at = format!("{}T00:00:00.000+03:00", d.format("%Y-%m-%d"));
        let (s, c, p) = if after {
            (150, 15, 4.0)
        } else {
            (100, 10, 5.0)
        };
        shows.push(json!({"date": at, "value": s}));
        clicks.push(json!({"date": at, "value": c}));
        positions.push(json!({"date": at, "value": p}));
        d += Duration::days(1);
    }
    ResponseTemplate::new(200).set_body_json(json!({"indicators": {
        "TOTAL_SHOWS": shows, "TOTAL_CLICKS": clicks, "AVG_SHOW_POSITION": positions}}))
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_fetch_fills_organic_rows(pool: PgPool) {
    let stub = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex(
            r"^/v4/user/1/hosts/[^/]+/search-queries/all/history$",
        ))
        .respond_with(webmaster_history)
        .mount(&stub)
        .await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (_, _, cookie) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "passport-organic@example.com", "name": "Тест", "password": "очень-длинный-пароль"})),
    )
    .await;
    let cookie = cookie.unwrap();
    let c = Some(cookie.as_str());
    let (_, me, _) = call(&app, "GET", "/api/auth/me", c, None).await;
    let user: Uuid = me["id"].as_str().unwrap().parse().unwrap();
    let (_, p, _) = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name": "Пиццерия"})),
    )
    .await;
    let project: Uuid = p["id"].as_str().unwrap().parse().unwrap();
    call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        c,
        Some(json!({"niche": "пицца", "website": "https://pizza.ru", "geography": "Москва"})),
    )
    .await;
    let (_, sources, _) = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/yandex"),
        c,
        None,
    )
    .await;
    let target = sources["target"].as_str().unwrap().to_owned();
    let uri = format!("/api/projects/{project}/passport-metrics");
    grant(
        &pool,
        project,
        user,
        "webmaster",
        "https:pizza.ru:443",
        &target,
        &[],
    )
    .await;

    // Company periods started 4 days ago: setting them queues the Webmaster fetch.
    let (status, m, _) = call(
        &app,
        "PUT",
        &format!("{uri}/period"),
        c,
        Some(json!({"scope": "", "key": "change", "value": change()})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m:?}");
    assert_eq!(m["fetching"], true);
    assert_eq!(worker.run_due().await.unwrap(), 1);

    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    assert_eq!(m["fetching"], false, "{m:?}");
    let row = |metric: &str| {
        m["company"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["metric"] == metric)
            .unwrap()
            .clone()
    };
    // Data through today − 3: evaluation = change + 1 … today − 3 = 2 days, paired with the last 2 baseline days.
    let shows = row("organic_impressions");
    assert_eq!(shows["left"]["value"], 200.0, "{shows:?}");
    assert_eq!(shows["right"]["value"], 300.0);
    assert_eq!(shows["change"]["n"], 2);
    assert_eq!(shows["change"]["relative"], 50.0);
    let clicks = row("organic_clicks");
    assert_eq!(clicks["left"]["value"], 20.0);
    assert_eq!(clicks["right"]["value"], 30.0);
    assert_eq!(row("organic_ctr")["change"]["trend"], "same");
    let position = row("organic_position");
    assert_eq!(position["left"]["value"], 5.0, "{position:?}");
    assert_eq!(position["right"]["value"], 4.0);
    assert_eq!(m["company"]["covered"], 2);

    // Baseline (whole), before (its last 2 days) and after, 4 metrics each.
    let n: i64 = sqlx::query_scalar(
        "select count(*) from passport_metric_facts where project_id = $1 and source = 'webmaster'",
    )
    .bind(project)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 3 * 4);
}

/// Metrika echoes the asked metrics: per day 100 visits, 80 users, and for a goal 5 target visits and 6 reaches.
fn metrika_goal_stat(req: &WireRequest) -> ResponseTemplate {
    let q: std::collections::HashMap<String, String> = req.url.query_pairs().into_owned().collect();
    let (d1, d2) = (q["date1"].clone(), q["date2"].clone());
    let days = (chrono::NaiveDate::parse_from_str(&d2, "%Y-%m-%d").unwrap()
        - chrono::NaiveDate::parse_from_str(&d1, "%Y-%m-%d").unwrap())
    .num_days() as f64
        + 1.0;
    let metrics: Vec<&str> = q["metrics"].split(',').collect();
    let totals: Vec<f64> = metrics
        .iter()
        .map(|m| {
            days * match *m {
                "ym:s:visits" => 100.0,
                "ym:s:users" => 80.0,
                m if m.ends_with("visits") => 5.0,
                _ => 6.0,
            }
        })
        .collect();
    ResponseTemplate::new(200).set_body_json(json!({
        "query": {"ids": [12345678], "date1": d1, "date2": d2, "metrics": metrics,
            "filters": "ym:s:startURLDomain=='pizza.ru'"},
        "totals": totals, "sampled": false, "data_lag": 60
    }))
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_fetch_fills_goal_rows(pool: PgPool) {
    let stub = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/management/v1/counter/12345678"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"counter": {
            "id": 12345678, "name": "Пиццерия", "site": "pizza.ru", "time_zone_name": "Europe/Moscow"}})))
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path("/management/v1/counter/12345678/goals"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"goals": [
            {"id": 101, "name": "Спасибо за заказ", "type": "url", "status": "Active"},
            {"id": 102, "name": "Звонок", "type": "call", "status": "Active"},
            {"id": 103, "name": "Старая", "type": "url", "status": "Archived"}
        ]})))
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path("/stat/v1/data"))
        .respond_with(metrika_goal_stat)
        .mount(&stub)
        .await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (_, _, cookie) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "passport-goal@example.com", "name": "Тест", "password": "очень-длинный-пароль"})),
    )
    .await;
    let cookie = cookie.unwrap();
    let c = Some(cookie.as_str());
    let (_, me, _) = call(&app, "GET", "/api/auth/me", c, None).await;
    let user: Uuid = me["id"].as_str().unwrap().parse().unwrap();
    let (_, p, _) = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name": "Пиццерия"})),
    )
    .await;
    let project: Uuid = p["id"].as_str().unwrap().parse().unwrap();
    call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        c,
        Some(json!({"niche": "пицца", "website": "https://pizza.ru", "geography": "Москва"})),
    )
    .await;
    let goals_uri = format!("/api/projects/{project}/traffic-readiness/metrika/goals");
    let goal_uri = format!("/api/projects/{project}/traffic-readiness/metrika/primary-goal");

    // Metrika not connected: no goal list, no goal.
    let (status, _, _) = call(&app, "GET", &goals_uri, c, None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": "101"}))).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (_, sources, _) = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/yandex"),
        c,
        None,
    )
    .await;
    let target = sources["target"].as_str().unwrap().to_owned();
    grant(&pool, project, user, "metrika", "12345678", &target, &[]).await;

    // The active goals of the bound counter.
    let (status, list, _) = call(&app, "GET", &goals_uri, c, None).await;
    assert_eq!(status, StatusCode::OK, "{list:?}");
    assert_eq!(list["counter"], "12345678");
    assert_eq!(
        list["goals"].as_array().unwrap().len(),
        2,
        "archived goals are not offered"
    );
    assert_eq!(list["goals"][0]["name"], "Спасибо за заказ");

    // An ID the counter does not list is refused.
    let (status, _, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": "103"}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": "abc"}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Picked, not checked yet: the passport still waits for a confirmed goal.
    let (status, tr, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": "101"}))).await;
    assert_eq!(status, StatusCode::OK, "{tr:?}");
    assert_eq!(tr["metrika"]["primary_goal"]["name"], "Спасибо за заказ");
    assert_eq!(tr["metrika"]["primary_goal"]["counter"], "12345678");
    assert!(tr["metrika"]["primary_goal"]["state"].is_null());
    let uri = format!("/api/projects/{project}/passport-metrics");
    let row = |m: &Value, metric: &str| {
        m["company"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["metric"] == metric)
            .unwrap()
            .clone()
    };
    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    assert_eq!(row(&m, "target_visits")["phase"], "no_goal");

    // The other Metrika values do not touch the goal.
    let (_, tr, _) = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/traffic-readiness/metrika"),
        c,
        Some(json!({"counter_id": "12345678"})),
    )
    .await;
    assert_eq!(tr["metrika"]["primary_goal"]["id"], "101");

    // «Работает»: the fetch reads the goal.
    let (status, tr, _) = call(
        &app,
        "PUT",
        &goal_uri,
        c,
        Some(json!({"goal_id": "101", "state": "works"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(tr["metrika"]["primary_goal"]["state"], "works");
    let (status, m, _) = call(
        &app,
        "PUT",
        &format!("{uri}/period"),
        c,
        Some(json!({"scope": "", "key": "change", "value": change()})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m:?}");
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    // Evaluation: change + 1 … yesterday = 4 days, paired with the last 4 baseline days.
    let target_visits = row(&m, "target_visits");
    assert_eq!(target_visits["left"]["value"], 20.0, "{target_visits:?}");
    assert_eq!(target_visits["right"]["value"], 20.0);
    assert_eq!(row(&m, "goal_reaches")["right"]["value"], 24.0);
    // 20 / 400 visits.
    assert_eq!(row(&m, "metrika_conversion")["right"]["value"], 5.0);
    assert_eq!(row(&m, "traffic")["right"]["value"], 400.0);

    // Another goal: the old goal's values are not shown, and opening the passport fetches again.
    call(
        &app,
        "PUT",
        &goal_uri,
        c,
        Some(json!({"goal_id": "102", "state": "works"})),
    )
    .await;
    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    assert!(row(&m, "target_visits")["right"].is_null(), "{m:?}");
    assert_eq!(m["fetching"], true);
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    assert_eq!(row(&m, "target_visits")["right"]["value"], 20.0);

    // Cleared: back to «Не настроена подтверждённая цель в Gate 2».
    let (_, tr, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": ""}))).await;
    assert!(tr["metrika"]["primary_goal"].is_null());
    let (_, m, _) = call(&app, "GET", &uri, c, None).await;
    assert_eq!(row(&m, "target_visits")["phase"], "no_goal");
}

/// 01 «Яндекс · Продукт/Услуга» step 2 (issue #4): the product goal is picked from the active goals of the counter
/// bound in the passport, independent of the company «Главная цель»; the step names what is missing.
#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_yandex_goal_from_counter_goals(pool: PgPool) {
    let stub = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/management/v1/counter/12345678/goals"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"goals": [
            {"id": 101, "name": "Спасибо за заказ", "type": "url", "status": "Active"},
            {"id": 104, "name": "Оформить заказ · форма", "type": "form", "status": "Active"},
            {"id": 103, "name": "Старая", "type": "url", "status": "Archived"}
        ]})))
        .mount(&stub)
        .await;
    let app = guru_http::router(state(pool.clone(), &stub.uri()));
    let (_, _, cookie) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "product-goal@example.com", "name": "Тест", "password": "очень-длинный-пароль"})),
    )
    .await;
    let cookie = cookie.unwrap();
    let c = Some(cookie.as_str());
    let (_, me, _) = call(&app, "GET", "/api/auth/me", c, None).await;
    let user: Uuid = me["id"].as_str().unwrap().parse().unwrap();
    let (_, p, _) = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name": "Яблоко"})),
    )
    .await;
    let project: Uuid = p["id"].as_str().unwrap().parse().unwrap();
    call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        c,
        Some(json!({"niche": "подарки", "website": "https://pizza.ru", "geography": "Москва"})),
    )
    .await;
    let (_, cat, _) = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/categories"),
        c,
        Some(json!({"name": "Сувениры"})),
    )
    .await;
    let (_, product, _) = call(
        &app,
        "POST",
        &format!("/api/projects/{project}/products"),
        c,
        Some(json!({"name": "Коза", "primary_category_id": cat["id"], "additional_category_ids": []})),
    )
    .await;
    let product = product["id"].as_str().unwrap().to_owned();
    let base = format!("/api/projects/{project}/products/{product}/traffic-readiness");
    let goal_uri = format!("{base}/yandex/goal");
    let goal_step = |body: &Value| {
        body["yandex"]["services"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "product-yandex-metrika")
            .unwrap()["steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "goal")
            .unwrap()
            .clone()
    };

    // Nothing picked: «Не выбрана»; the hint names the main action and the goal.
    let (_, body, _) = call(&app, "GET", &base, c, None).await;
    assert!(body["yandex"]["goal"].is_null());
    assert_eq!(goal_step(&body)["missing"], json!(["main_action", "goal"]));
    assert_eq!(goal_step(&body)["can_confirm"], false);

    // Metrika not connected: 409.
    let (status, _, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": "104"}))).await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (_, sources, _) = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/yandex"),
        c,
        None,
    )
    .await;
    let target = sources["target"].as_str().unwrap().to_owned();
    grant(&pool, project, user, "metrika", "12345678", &target, &[]).await;

    // Not an active goal of the counter / not digits: 422.
    let (status, _, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": "103"}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": "x"}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Picked without a company «Главная цель»: name from Metrika, kept with the other values.
    let (status, body, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": "104"}))).await;
    assert_eq!(status, StatusCode::OK, "{body:?}");
    assert_eq!(body["yandex"]["goal"]["id"], "104");
    assert_eq!(body["yandex"]["goal"]["name"], "Оформить заказ · форма");
    assert_eq!(body["yandex"]["goal"]["counter"], "12345678");
    assert_eq!(goal_step(&body)["missing"], json!(["main_action"]));
    let (_, body, _) = call(
        &app,
        "PUT",
        &format!("{base}/yandex/values"),
        c,
        Some(json!({"main_action": "Оформить заказ"})),
    )
    .await;
    assert_eq!(body["yandex"]["goal"]["id"], "104", "values keep the goal");
    assert_eq!(goal_step(&body)["missing"], json!([]));
    assert_eq!(goal_step(&body)["can_confirm"], true);
    let (_, tr, _) = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/traffic-readiness"),
        c,
        None,
    )
    .await;
    assert!(
        tr["metrika"]["primary_goal"].is_null(),
        "the company goal is not touched"
    );

    // Cleared.
    let (_, body, _) = call(&app, "PUT", &goal_uri, c, Some(json!({"goal_id": ""}))).await;
    assert!(body["yandex"]["goal"].is_null());
    assert_eq!(body["yandex"]["main_action"], "Оформить заказ");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn webmaster_refresh_updates_exact_product_search_statuses(pool: PgPool) {
    use wiremock::matchers::query_param;

    let stub = MockServer::start().await;
    let monitored_path = r"^/v4/user/1/hosts/[^/]+/important-urls$";
    let samples_path = r"^/v4/user/1/hosts/[^/]+/search-urls/in-search/samples$";
    Mock::given(method("GET")).and(path_regex(monitored_path))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"urls":[
            {"url":"https://pizza.ru/koza-yolka","search_status":{
                "searchable":false,"excluded_url_status":"LOW_QUALITY","target_url":"https://pizza.ru/other"
            }},
            {"url":"https://other.ru/unknown","search_status":{"searchable":true}}
        ]}))).expect(1).mount(&stub).await;
    let page = (0..100)
        .map(|id| json!({"url":format!("https://pizza.ru/item-{id}")}))
        .collect::<Vec<_>>();
    Mock::given(method("GET"))
        .and(path_regex(samples_path))
        .and(query_param("offset", "0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"count":101,"samples":page})))
        .expect(1)
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(samples_path))
        .and(query_param("offset", "100"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"count":101,"samples":[
                {"url":"https://pizza.ru/abazhur"}
            ]})),
        )
        .expect(1)
        .mount(&stub)
        .await;

    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let kind = guru_http::jobs::webmaster_product_index::KIND;
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state)
            .into_iter()
            .filter(|handler| handler.kind() == kind)
            .collect(),
    );
    let (_, _, cookie) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({
            "email":"webmaster-index@example.com","name":"Тест","password":"очень-длинный-пароль"
        })),
    )
    .await;
    let cookie = cookie.unwrap();
    let c = Some(cookie.as_str());
    let (_, me, _) = call(&app, "GET", "/api/auth/me", c, None).await;
    let user: Uuid = me["id"].as_str().unwrap().parse().unwrap();
    let (_, project, _) = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name":"Мастерская"})),
    )
    .await;
    let project: Uuid = project["id"].as_str().unwrap().parse().unwrap();
    let root = format!("/api/projects/{project}");
    let url = |suffix: &str| format!("{root}/{suffix}");
    let (status, _, _) = call(
        &app,
        "PUT",
        &url("profile"),
        c,
        Some(json!({"website":"https://pizza.ru/"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, category, _) = call(
        &app,
        "POST",
        &url("categories"),
        c,
        Some(json!({"name":"Подарки"})),
    )
    .await;
    let mut ids = Vec::new();
    let mut products = serde_json::Map::new();
    for (name, path) in [
        ("Абажур", "/abazhur"),
        ("Коза", "/koza-yolka"),
        ("Другая страница", "/other"),
    ] {
        let (_, product, _) = call(
            &app,
            "POST",
            &url("products"),
            c,
            Some(json!({
                "name":name,"continuum":"pure_product","primary_category_id":category["id"]
            })),
        )
        .await;
        let id = product["id"].as_str().unwrap().to_owned();
        products.insert(id.clone(), json!(format!("https://pizza.ru{path}")));
        ids.push(id);
    }
    let (status, result, _) = call(
        &app,
        "PUT",
        &url("marketing-system"),
        c,
        Some(json!({
            "infra":[],"channels":[],"platform":{"products":products}
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result:?}");
    let product = |index: usize| url(&format!("products/{}/traffic-readiness", ids[index]));
    let (_, manual, _) = call(
        &app,
        "PUT",
        &format!("{}/yandex/values", product(1)),
        c,
        Some(json!({
            "indexed":"no","checked_note":"Ручная проверка от 12 декабря"
        })),
    )
    .await;
    assert_eq!(
        manual["yandex"]["checked_note"],
        "Ручная проверка от 12 декабря"
    );
    // Before #109, the manual status had no provenance columns. The
    // stored inspection review still identifies the precise URL and date.
    let manual_product: Uuid = ids[2].parse().unwrap();
    let review_date = "2026-12-12T10:00:00Z"
        .parse::<chrono::DateTime<Utc>>()
        .unwrap();
    sqlx::query(
        "insert into product_yandex (product_id, project_id, indexed, checked_note)
                 values ($1,$2,'no','Проверено 12.12.2026')",
    )
    .bind(manual_product)
    .bind(project)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "insert into product_yandex_reviews
        (product_id, project_id, service_id, step_id, result, fingerprint, checked_at)
        values ($1,$2,'product-yandex-webmaster','indexing','passed',$3,$4)",
    )
    .bind(manual_product)
    .bind(project)
    .bind(
        json!([
            manual_product,
            "website",
            "https://pizza.ru/other",
            "technical-v1"
        ])
        .to_string(),
    )
    .bind(review_date)
    .execute(&pool)
    .await
    .unwrap();
    grant(
        &pool,
        project,
        user,
        "webmaster",
        "https:pizza.ru:443",
        "https://pizza.ru/",
        &[],
    )
    .await;
    let refresh = || async {
        let (status, result, _) = call(
            &app,
            "POST",
            &url("passport-metrics/fetch"),
            c,
            Some(json!({"source":"webmaster"})),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{result:?}");
    };
    let read = |index| {
        let uri = product(index);
        let app = &app;
        async move {
            let (status, result, _) = call(app, "GET", &uri, c, None).await;
            assert_eq!(status, StatusCode::OK, "{result:?}");
            result["yandex"].clone()
        }
    };
    // Before any queued refresh, the manual selector follows the exact URL.
    let landing = |path: &'static str| {
        let pool = &pool;
        let id = &ids[1];
        async move {
            sqlx::query(
                "update company_marketing_system
                  set platform = jsonb_set(platform, array['products',$2], to_jsonb($3::text))
                  where project_id = $1",
            )
            .bind(project)
            .bind(id)
            .bind(path)
            .execute(pool)
            .await
            .unwrap();
        }
    };
    let save_manual = |input| {
        let app = &app;
        let uri = format!("{}/yandex/values", product(1));
        async move {
            let (status, body, _) = call(app, "PUT", &uri, c, Some(input)).await;
            assert_eq!(status, StatusCode::OK, "{body:?}");
            body["yandex"].clone()
        }
    };
    let note = "Ручная проверка от 12 декабря";
    let original = "https://pizza.ru/koza-yolka";
    let moved_url = "https://pizza.ru/koza-yolka?variant=new";
    assert_eq!(read(1).await["indexed"], "no");
    assert_eq!(read(1).await["webmaster_index"], Value::Null);
    assert_eq!(read(2).await["indexed"], "no");
    landing(moved_url).await;
    let moved = read(1).await;
    assert_eq!(moved["indexed"], Value::Null);
    assert_eq!(moved["checked_note"], note);
    assert_eq!(
        save_manual(json!({"checked_note":note})).await["indexed"],
        Value::Null
    );
    landing(original).await;
    assert_eq!(read(1).await["indexed"], "no");

    landing(moved_url).await;
    let reconfirmed = save_manual(json!({"indexed":"no","checked_note":note})).await;
    assert_eq!(reconfirmed["indexed"], "no");
    assert_eq!(read(1).await["indexed"], "no");
    landing(original).await;
    assert_eq!(read(1).await["indexed"], Value::Null);
    let restored = save_manual(json!({"indexed":"yes","checked_note":note})).await;
    assert_eq!(restored["indexed"], "yes");

    refresh().await;
    refresh().await;
    assert_eq!(read(0).await["webmaster_index"]["state"], "checking");
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let shade = read(0).await;
    let shade_verified = shade["webmaster_index"]["evidence"].clone();
    assert_eq!(shade_verified["indexed"], "yes");
    assert_eq!(shade_verified["source"], "search_list");
    let goat = read(1).await;
    assert_eq!(goat["webmaster_index"]["evidence"]["indexed"], "no");
    assert_eq!(
        goat["webmaster_index"]["evidence"]["exclusion_reason"],
        "LOW_QUALITY"
    );
    assert_eq!(goat["checked_note"], "Ручная проверка от 12 декабря");
    let other = read(2).await;
    assert_eq!(other["webmaster_index"]["state"], "unconfirmed");
    assert_eq!(other["webmaster_index"]["evidence"]["indexed"], "no");
    assert_eq!(other["webmaster_index"]["evidence"]["source"], "manual");
    assert_eq!(
        other["webmaster_index"]["evidence"]["checked_at"],
        "2026-12-12T10:00:00Z"
    );
    assert_eq!(other["checked_note"], "Проверено 12.12.2026");

    stub.verify().await;
    stub.reset().await;
    Mock::given(method("GET"))
        .and(path_regex(monitored_path))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"urls":[
            {"url":"https://pizza.ru/abazhur","search_status":{"searchable":false}}
        ]})))
        .expect(1)
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(samples_path))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"count":1,"samples":[
                {"url":"https://pizza.ru/abazhur"}
            ]})),
        )
        .expect(1)
        .mount(&stub)
        .await;
    refresh().await;
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let changed = read(0).await;
    assert_eq!(changed["webmaster_index"]["state"], "unconfirmed");
    assert_eq!(changed["webmaster_index"]["evidence"], shade_verified);
    assert_eq!(
        read(1).await["webmaster_index"]["evidence"],
        goat["webmaster_index"]["evidence"]
    );

    sqlx::query("update company_marketing_system set platform = jsonb_set(platform, array['products',$2], to_jsonb($3::text)) where project_id = $1")
        .bind(project).bind(&ids[0]).bind("https://pizza.ru/abazhur?variant=new")
        .execute(&pool).await.unwrap();
    sqlx::query("update company_marketing_system set platform = jsonb_set(platform, array['products',$2], to_jsonb($3::text)) where project_id = $1")
        .bind(project).bind(&ids[2]).bind("https://pizza.ru/other?variant=new")
        .execute(&pool).await.unwrap();
    let moved_manual = read(2).await;
    assert_eq!(moved_manual["webmaster_index"]["state"], "not_checked");
    assert_eq!(moved_manual["webmaster_index"]["evidence"], Value::Null);
    assert_eq!(moved_manual["checked_note"], "Проверено 12.12.2026");
    let switched = read(0).await;
    assert_eq!(switched["webmaster_index"]["state"], "not_checked");
    assert_eq!(switched["webmaster_index"]["evidence"], Value::Null);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_metrika_import_keeps_separate_entry_pages_and_last_complete_result(pool: PgPool) {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use wiremock::matchers::query_param;

    let stub = MockServer::start().await;
    let sampled = Arc::new(AtomicBool::new(false));
    let sampled_reply = sampled.clone();
    Mock::given(method("GET"))
        .and(path("/management/v1/counter/12345678"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"counter": {
            "id":12345678, "name":"Пиццерия", "site":"pizza.ru", "time_zone_name":"Europe/Moscow"
        }})))
        .mount(&stub)
        .await;
    Mock::given(method("GET"))
        .and(path("/stat/v1/data"))
        .and(query_param("dimensions", "ym:s:startURL"))
        .respond_with(move |req: &WireRequest| {
            let q: BTreeMap<_, _> = req.url.query_pairs().into_owned().collect();
            ResponseTemplate::new(200).set_body_json(json!({
                "query": {"ids":[12345678],"date1":q["date1"],"date2":q["date2"],
                    "metrics":["ym:s:visits","ym:s:users"],"dimensions":["ym:s:startURL"],"filters":q["filters"]},
                "data":[
                    {"dimensions":[{"name":"https://pizza.ru/kollekcii?utm_source=search"}],"metrics":[1,1]},
                    {"dimensions":[{"name":"https://pizza.ru/kollekcii?utm_source=rsya"}],"metrics":[1,1]},
                    {"dimensions":[{"name":"https://pizza.ru/koza?shape=red"}],"metrics":[1,1]},
                    {"dimensions":[{"name":"https://pizza.ru/koza?shape=blue"}],"metrics":[4,4]}
                ],
                "total_rows":4,"total_rows_rounded":false,"sampled":sampled_reply.load(Ordering::SeqCst),
                "contains_sensitive_data":false,"data_lag":60,"totals":[7,5]
            }))
        })
        .with_priority(1)
        .mount(&stub).await;
    Mock::given(method("GET"))
        .and(path("/stat/v1/data"))
        .respond_with(|req: &WireRequest| {
            let q: BTreeMap<_, _> = req.url.query_pairs().into_owned().collect();
            if !q["filters"].contains("ym:s:startURL==") {
                return metrika_stat(req);
            }
            assert!(q["filters"].contains("/kollekcii?utm_source=search"));
            assert!(q["filters"].contains("/kollekcii?utm_source=rsya"));
            assert!(!q["filters"].contains("/koza"));
            ResponseTemplate::new(200).set_body_json(json!({
                "query": {"ids":[12345678],"date1":q["date1"],"date2":q["date2"],
                   "metrics":["ym:s:visits","ym:s:users"],"filters":q["filters"]},
                "totals":[2,1],"sampled":false,"contains_sensitive_data":false,"data_lag":60
            }))
        })
        .with_priority(5)
        .mount(&stub)
        .await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (status, _, cookie) = call(&app, "POST", "/api/auth/register", None, Some(json!({
        "email":"metrika-entry-page@example.com", "name":"Тест", "password":"очень-длинный-пароль"
    }))).await;
    assert_eq!(status, StatusCode::CREATED);
    let cookie = cookie.unwrap();
    let c = Some(cookie.as_str());
    let (_, me, _) = call(&app, "GET", "/api/auth/me", c, None).await;
    let user: Uuid = me["id"].as_str().unwrap().parse().unwrap();
    let (_, project, _) = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name":"Gift shop"})),
    )
    .await;
    let project: Uuid = project["id"].as_str().unwrap().parse().unwrap();
    let root = format!("/api/projects/{project}");
    let (status, _, _) = call(
        &app,
        "PUT",
        &format!("{root}/profile"),
        c,
        Some(json!({
            "website":"https://pizza.ru/", "niche":"подарки", "geography":"Москва"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, category, _) = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Игрушки"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, product, _) = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({
            "name":"Коза","primary_category_id":category["id"],"additional_category_ids":[]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let product = product["id"].as_str().unwrap();
    let (status, platform, _) = call(&app, "PUT", &format!("{root}/marketing-system"), c, Some(json!({
        "platform":{"fixed":{"catalog":"/kollekcii"},"products":{product:"https://pizza.ru/koza?shape=red"}},
        "channels":[],"infra":[]
    }))).await;
    assert_eq!(status, StatusCode::OK, "{platform:?}");
    let (_, sources, _) = call(&app, "GET", &format!("{root}/yandex"), c, None).await;
    grant(
        &pool,
        project,
        user,
        "metrika",
        "12345678",
        sources["target"].as_str().unwrap(),
        &[],
    )
    .await;
    let period_uri = format!("{root}/passport-metrics/period");
    let (status, setup, _) = call(
        &app,
        "PUT",
        &period_uri,
        c,
        Some(json!({"scope":"","key":"duration","value":"7"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{setup:?}");
    let set_window = |change: chrono::NaiveDate| {
        call(
            &app,
            "PUT",
            &period_uri,
            c,
            Some(json!({"scope":"","key":"change","value":change.to_string()})),
        )
    };
    let later = today() - Duration::days(40);
    let (status, setup, _) = set_window(later).await;
    assert_eq!(status, StatusCode::OK, "{setup:?}");
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let company_uri = format!("{root}/evaluation/data");
    let product_uri = format!("{company_uri}?product_id={product}");
    let find = |body: &Value, key: &str| {
        body["metrika_landings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["key"] == key)
            .unwrap()
            .clone()
    };
    let (_, company, _) = call(&app, "GET", &company_uri, c, None).await;
    let catalog = find(&company, "fixed:catalog");
    assert_eq!(catalog["fact"]["visits"], 2, "{catalog:?}");
    assert_eq!(catalog["fact"]["visitors"], 1);
    assert_eq!(catalog["fact"]["target_visits"], Value::Null);
    let (_, product_data, _) = call(&app, "GET", &product_uri, c, None).await;
    let chosen = find(&product_data, &format!("product:{product}"));
    assert_eq!(chosen["fact"]["visits"], 1, "{chosen:?}");
    assert_eq!(chosen["fact"]["visitors"], 1);
    assert_eq!(
        product_data["metrika_landings"].as_array().unwrap().len(),
        1
    );
    let imports = || {
        sqlx::query_scalar::<_, i64>(
        "select count(*) from evaluation_imports where project_id=$1 and tool='yandex_metrika' and kind='report'",
    ).bind(project).fetch_one(&pool)
    };
    let before = imports().await.unwrap();
    assert_eq!(before, 3);
    let refresh = || {
        guru_http::jobs::passport_fetch::enqueue(
            &pool,
            user,
            project,
            guru_http::jobs::passport_fetch::METRIKA,
            "manual",
        )
    };
    refresh().await.unwrap();
    assert_eq!(worker.run_due().await.unwrap(), 1);
    assert_eq!(imports().await.unwrap(), before);
    sampled.store(true, Ordering::SeqCst);
    refresh().await.unwrap();
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let (_, data, _) = call(&app, "GET", &company_uri, c, None).await;
    let retained = find(&data, "fixed:catalog");
    assert_eq!(retained["fact"]["visits"], 2);
    assert_eq!(retained["issue"]["issue"], "incomplete");
    assert_eq!(imports().await.unwrap(), before);

    // Choosing an earlier completed week must use its last successful reading on both scopes.
    sampled.store(false, Ordering::SeqCst);
    let earlier = later - Duration::days(7);
    let product_key = format!("product:{product}");
    for (selected, previous) in [(earlier, later), (later, earlier)] {
        let (status, setup, _) = set_window(selected).await;
        assert_eq!(status, StatusCode::OK, "{setup:?}");
        assert_eq!(worker.run_due().await.unwrap(), 1);
        let start = (selected + Duration::days(1)).to_string();
        let end = (selected + Duration::days(7)).to_string();
        let old_end = (previous + Duration::days(7)).to_string();
        for (uri, key) in [
            (&company_uri, "fixed:catalog"),
            (&product_uri, &product_key),
        ] {
            let (status, data, _) = call(&app, "GET", uri, c, None).await;
            assert_eq!(status, StatusCode::OK, "{data:?}");
            let landing = find(&data, key);
            assert_eq!(landing["fact"]["start"], start, "{landing:?}");
            assert_eq!(landing["fact"]["end"], end, "{landing:?}");
            assert_eq!(landing["issue"], Value::Null);
            assert!(data["history"].as_array().unwrap().iter().any(|entry| {
                entry["tool"] == "yandex_metrika"
                    && entry["period_end"] == old_end
                    && matches!(entry["status"].as_str(), Some("imported" | "updated"))
            }));
        }
        assert_eq!(imports().await.unwrap(), before * 2);
    }
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_webmaster_import_keeps_exact_pages_and_daily_coverage(pool: PgPool) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU8, Ordering};

    let stub = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex(
            r"^/v4/user/1/hosts/[^/]+/search-queries/all/history$",
        ))
        .respond_with(webmaster_history)
        .mount(&stub)
        .await;
    let stage = Arc::new(AtomicU8::new(0));
    let response_stage = stage.clone();
    Mock::given(method("POST"))
        .and(path_regex(r"^/v4/user/1/hosts/[^/]+/query-analytics/list$"))
        .respond_with(move |req: &WireRequest| {
            let body: Value = req.body_json().unwrap();
            assert_eq!(body["search_location"], "WEB_LOCATION");
            assert_eq!(body["device_type_indicator"], "ALL");
            assert!(body.get("region_ids").is_none());
            let filter = &body["filters"]["text_filters"][0];
            assert_eq!(filter["operation"], "TEXT_MATCH");
            let url = filter["value"].as_str().unwrap();
            let phase = response_stage.load(Ordering::SeqCst);
            if phase == 2 {
                return ResponseTemplate::new(429)
                    .set_body_json(json!({"error_code":"TOO_MANY_REQUESTS"}));
            }
            let stats = |days: &[(i64, u64, u64)]| {
                days.iter()
                    .flat_map(|&(ago, impressions, clicks)| {
                        let date = (today() - Duration::days(ago)).to_string();
                        [
                            json!({"date": date, "field": "IMPRESSIONS", "value": impressions}),
                            json!({"date": date, "field": "CLICKS", "value": clicks}),
                            json!({"date": date, "field": "POSITION", "value": 4.0}),
                        ]
                    })
                    .collect::<Vec<_>>()
            };
            let row = |url: &str, stats| {
                json!({
                    "text_indicator": {"type": "URL", "value": url},
                    "statistics": stats
                })
            };
            const QUERY: &str = "Купить символ 2027 года";
            let product_url = "https://pizza.ru/simvol-2027-koza";
            let catalog_url = "https://pizza.ru/kollekcii";
            let paired_rows = match (
                body["text_indicator"].as_str(),
                filter["text_indicator"].as_str(),
            ) {
                (Some("QUERY"), Some("URL")) => Some(if url == catalog_url {
                    vec![json!({
                        "text_indicator": {"type": "QUERY", "value": QUERY},
                        "statistics": stats(&[(2, 50, 1)])
                    })]
                } else {
                    Vec::new()
                }),
                (Some("URL"), Some("QUERY")) if url == "Каталог подарков" => {
                    Some(Vec::new())
                }
                (Some("URL"), Some("QUERY")) => {
                    assert_eq!(url, QUERY);
                    Some(vec![
                        row(
                            product_url,
                            stats(&[(2, if phase == 1 { 120 } else { 100 }, 4)]),
                        ),
                        row(catalog_url, stats(&[(2, 50, 1)])),
                    ])
                }
                (Some("URL"), Some("URL")) => None,
                other => panic!("unexpected filter {other:?}"),
            };
            if let Some(rows) = paired_rows {
                return ResponseTemplate::new(200).set_body_json(json!({
                    "count": rows.len(), "text_indicator_to_statistics": rows
                }));
            }
            let complete_window = (2..=8)
                .map(|ago| (ago, 100, if ago == 2 { 4 } else { 6 }))
                .chain((10..=16).map(|ago| (ago, 100, if ago == 10 { 2 } else { 5 })))
                .collect::<Vec<_>>();
            let rows = match url {
                "https://pizza.ru/kollekcii" => vec![
                    row("https://pizza.ru/Kollekcii", stats(&[(2, 900, 90)])),
                    row(
                        url,
                        if phase == 0 {
                            stats(&[(4, 100, 5), (2, 100, 5)])
                        } else if phase == 3 {
                            stats(&complete_window)
                        } else {
                            stats(&[(2, 120, 6)])
                        },
                    ),
                ],
                "https://pizza.ru/simvol-2027-koza" if phase == 3 => {
                    let days: Vec<_> = (2..=8).map(|ago| (ago, 100, 3)).collect();
                    vec![row(url, stats(&days))]
                }
                "https://pizza.ru/simvol-2027-koza" => vec![row(url, stats(&[(2, 100, 3)]))],
                "https://pizza.ru/shapka-koza" if phase == 3 => {
                    let days: Vec<_> = (2..=8).map(|ago| (ago, 30, 2)).collect();
                    vec![row(url, stats(&days))]
                }
                "https://pizza.ru/shapka-koza" => vec![row(url, stats(&[(2, 30, 2)]))],
                "https://pizza.ru/" => Vec::new(),
                other => panic!("unexpected URL {other}"),
            };
            ResponseTemplate::new(200).set_body_json(json!({
                "count": rows.len(), "text_indicator_to_statistics": rows
            }))
        })
        .mount(&stub)
        .await;

    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (_, _, cookie) = call(&app, "POST", "/api/auth/register", None, Some(json!({
        "email":"webmaster-organic-page@example.com", "name":"Тест", "password":"очень-длинный-пароль"
    }))).await;
    let cookie = cookie.unwrap();
    let c = Some(cookie.as_str());
    let (_, me, _) = call(&app, "GET", "/api/auth/me", c, None).await;
    let user = me["id"].as_str().unwrap().parse().unwrap();
    let (_, project, _) = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name":"Gift shop"})),
    )
    .await;
    let project = project["id"].as_str().unwrap().parse().unwrap();
    let root = format!("/api/projects/{project}");
    let (status, _, _) = call(
        &app,
        "PUT",
        &format!("{root}/profile"),
        c,
        Some(json!({
            "website":"https://pizza.ru/", "niche":"подарки", "geography":"Москва"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, category, _) = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Игрушки"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, product, _) = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({
            "name":"Коза","primary_category_id":category["id"],"additional_category_ids":[]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let product = product["id"].as_str().unwrap();
    let (status, hat, _) = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({
            "name":"Шапка Коза","continuum":"pure_product","primary_category_id":category["id"]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{hat:?}");
    let hat = hat["id"].as_str().unwrap();
    let (status, platform, _) = call(
        &app,
        "PUT",
        &format!("{root}/marketing-system"),
        c,
        Some(json!({
            "platform":{
                "fixed":{"catalog":"/kollekcii"},
                "products":{
                    product:"https://pizza.ru/simvol-2027-koza",
                    hat:"https://pizza.ru/shapka-koza"
                }
            },
            "channels":[],"infra":[]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{platform:?}");
    let (status, audit, _) = call(
        &app,
        "POST",
        &format!("{root}/site-audit/product-pages/{product}"),
        c,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{audit:?}");
    for (page, phrase, volume) in [
        (
            format!("product:{product}"),
            "Купить символ 2027 года",
            "1200",
        ),
        ("catalog-hub".into(), "Каталог подарков", "900"),
    ] {
        let (status, semantics, _) = call(
            &app,
            "POST",
            &format!("{root}/site-audit/semantics/import"),
            c,
            Some(json!({
                "page":page,
                "mode":"add",
                "rows":[
                    ["Отчёт Директа"],
                    ["Фраза","Объём показов/мес","Цена клика, руб."],
                    [phrase,volume,"15"]
                ]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{semantics:?}");
        let pages = semantics["semantics"].as_array().unwrap();
        let term = &pages.iter().find(|row| row["page"] == page).unwrap()["keywords"][0];
        assert_eq!(term["value"], phrase);
        assert_eq!(term["metrics"]["vol"], volume);
    }
    grant(
        &pool,
        project,
        user,
        "webmaster",
        "https:pizza.ru:443",
        "https://pizza.ru/",
        &[],
    )
    .await;
    let (status, period, _) = call(
        &app,
        "PUT",
        &format!("{root}/passport-metrics/period"),
        c,
        Some(json!({
            "scope":"","key":"change","value":(today() - Duration::days(15)).to_string()
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{period:?}");
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let company_uri = format!("{root}/evaluation/data");
    let product_uri = format!("{company_uri}?product_id={product}");
    let get_page = |response: &Value, key: &str| {
        response["webmaster_landings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["key"] == key)
            .unwrap()
            .clone()
    };
    let active_count = || async {
        sqlx::query_scalar::<_, i64>(
            "select count(*) from evaluation_imports
               where project_id = $1 and source = 'api' and tool = 'yandex_organic'",
        )
        .bind(project)
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    let repeat = || async {
        let (status, answer, _) = call(
            &app,
            "POST",
            &format!("{root}/passport-metrics/fetch"),
            c,
            Some(json!({
                "source":"webmaster"
            })),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{answer:?}");
        assert_eq!(worker.run_due().await.unwrap(), 2);
    };
    let index_at = chrono::Utc::now();
    let catalog_url = "https://pizza.ru/kollekcii";
    let product_url = "https://pizza.ru/simvol-2027-koza";
    guru_db::webmaster_checks::upsert(
        &pool,
        project,
        "product_index",
        index_at,
        &json!({
            "site":"https://pizza.ru/", "host_id":"https:pizza.ru:443",
            "attempted":[catalog_url, product_url], "verified":[catalog_url, product_url],
            "confirmed":{
                (catalog_url):{"source":"important_pages","indexed":"no","checked_at":index_at},
                (product_url):{"source":"search_list","indexed":"yes","checked_at":index_at}
            }
        }),
    )
    .await
    .unwrap();
    let upstream_count = stub.received_requests().await.unwrap().len();
    let (_, company, _) = call(&app, "GET", &company_uri, c, None).await;
    let index_rows = company["webmaster_monitoring"]["index"].as_array().unwrap();
    assert_eq!(index_rows.len(), 1);
    assert_eq!(index_rows[0]["url"], catalog_url);
    assert_eq!(index_rows[0]["evidence"]["source"], "important_pages");
    assert_eq!(index_rows[0]["evidence"]["indexed"], "no");
    assert!(
        company["webmaster_monitoring"]["attempts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|attempt| attempt["page_key"] != format!("product:{product}"))
    );
    let catalog = get_page(&company, "fixed:catalog");
    assert_eq!(catalog["totals"]["impressions"], 200, "{catalog:?}");
    assert_eq!(catalog["totals"]["clicks"], 10);
    assert_eq!(
        catalog["totals"]["ctr"]
            .as_str()
            .unwrap()
            .parse::<f64>()
            .unwrap(),
        5.0
    );
    assert_eq!(catalog["days"].as_array().unwrap().len(), 2);
    assert_eq!(catalog["expected_days"], 28);
    assert!(get_page(&company, "fixed:home")["totals"].is_null());
    let (_, product_data, _) = call(&app, "GET", &product_uri, c, None).await;
    assert!(product_data.get("webmaster_monitoring").is_none());
    assert_eq!(
        stub.received_requests().await.unwrap().len(),
        upstream_count
    );
    let koza = get_page(&product_data, &format!("product:{product}"));
    assert_eq!(
        product_data["webmaster_landings"].as_array().unwrap().len(),
        1
    );
    assert_eq!(koza["totals"]["impressions"], 100);
    assert_eq!(
        koza["totals"]["ctr"]
            .as_str()
            .unwrap()
            .parse::<f64>()
            .unwrap(),
        3.0
    );
    let query = &koza["queries"][0];
    assert_eq!(query["phrase"], "Купить символ 2027 года");
    assert!(query["target"].is_object());
    assert!(query["target"]["wordstat_frequency"].is_null());
    assert_eq!(query["status"], "several_pages", "{query:?}");
    assert_eq!(query["urls"][0]["current"]["totals"]["impressions"], 100);
    assert_eq!(query["urls"][0]["current"]["totals"]["clicks"], 4);
    assert_eq!(query["urls"][1]["current"]["totals"]["impressions"], 50);
    assert_eq!(query["urls"][1]["current"]["totals"]["clicks"], 1);
    assert!(query["urls"][0]["change"].is_null());
    let catalog_queries = catalog["queries"].as_array().unwrap();
    let company_target = catalog_queries
        .iter()
        .find(|row| row["phrase"] == "Каталог подарков")
        .unwrap();
    assert!(company_target["target"].is_object());
    assert!(company_target["target"]["wordstat_frequency"].is_null());
    let company_query = catalog_queries
        .iter()
        .find(|row| row["phrase"] == "Купить символ 2027 года")
        .unwrap();
    assert_eq!(company_query["status"], "unassessed");
    assert_eq!(company_query["urls"].as_array().unwrap().len(), 1);
    assert_eq!(
        company_query["urls"][0]["url"],
        "https://pizza.ru/kollekcii"
    );

    let table = json!([{"name":"webmaster", "rows":[
        ["Дата", "Хост", "URL", "Запрос", "Регион", "Клики", "Показы", "Позиция"],
        [(today() - Duration::days(2)).to_string(), "pizza.ru",
          "/simvol-2027-koza", "Купить символ 2027 года", "Москва", "2", "25", "4"],
        [(today() - Duration::days(2)).to_string(), "pizza.ru",
          "/simvol-2027-koza", "Купить символ 2027 года", "Казань", "1", "20", "5"]
    ]}]);
    let upload = format!("{root}/evaluation/imports");
    let file = json!({
        "file_name":"webmaster.tsv","sheets":table,
        "entry":{"tool":"yandex_organic","product_id":product}
    });
    let (status, preview, _) = call(
        &app,
        "POST",
        &format!("{upload}/preview"),
        c,
        Some(file.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview:?}");
    assert_eq!(
        preview["report"]["evidence"]["webmaster_query_file"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let mut meta = preview["report"]["meta"].clone();
    meta["account_id"] = json!("https:pizza.ru:443");
    meta["scope"] = json!("product");
    meta["product_id"] = json!(product);
    meta["confirmed"] = json!(true);
    let mut confirmed = file;
    confirmed["meta"] = meta;
    let (status, receipt, _) = call(&app, "POST", &upload, c, Some(confirmed)).await;
    assert_eq!(status, StatusCode::OK, "{receipt:?}");
    assert_eq!(receipt["outcome"]["kind"], "imported", "{receipt:?}");
    assert_eq!(receipt["campaigns"], 0);
    let (_, product_data, _) = call(&app, "GET", &product_uri, c, None).await;
    let koza = get_page(&product_data, &format!("product:{product}"));
    assert_eq!(koza["totals"]["impressions"], 100);
    assert_eq!(
        koza["queries"][0]["urls"][0]["current"]["totals"]["impressions"],
        100
    );
    assert_eq!(koza["query_exports"].as_array().unwrap().len(), 2);
    assert_eq!(koza["query_exports"][1]["region"], "Москва");
    assert_eq!(
        koza["query_exports"][1]["queries"][0]["urls"][0]["current"]["totals"]["impressions"],
        25
    );

    let before_repeat = active_count().await;
    assert!(before_repeat >= 2);
    repeat().await;
    assert_eq!(active_count().await, before_repeat);

    stage.store(1, Ordering::SeqCst);
    repeat().await;
    let (_, company, _) = call(&app, "GET", &company_uri, c, None).await;
    let catalog = get_page(&company, "fixed:catalog");
    assert_eq!(catalog["totals"]["impressions"], 220, "{catalog:?}");
    assert_eq!(catalog["days"].as_array().unwrap().len(), 2);
    let (_, product_data, _) = call(&app, "GET", &product_uri, c, None).await;
    let koza = get_page(&product_data, &format!("product:{product}"));
    assert_eq!(koza["totals"]["impressions"], 100);
    assert_eq!(
        koza["queries"][0]["urls"][0]["current"]["totals"]["impressions"],
        120
    );
    stage.store(2, Ordering::SeqCst);
    repeat().await;
    let (_, company, _) = call(&app, "GET", &company_uri, c, None).await;
    assert_eq!(get_page(&company, "fixed:catalog"), catalog);

    // #67: the Gate 6 report and export read the same saved page observations.
    let day = |ago| (today() - Duration::days(ago)).to_string();
    let report_period = guru_db::passport_periods::Row {
        scope: "company".into(),
        change: day(9),
        duration: "7".into(),
        custom: "42".into(),
        from_date: day(16),
        after_date: day(8),
    };
    guru_db::passport_periods::save(&pool, project, &report_period)
        .await
        .unwrap();
    stage.store(3, Ordering::SeqCst);
    repeat().await;

    let (_, sources, _) = call(&app, "GET", &format!("{root}/yandex"), c, None).await;
    grant(
        &pool,
        project,
        user,
        "metrika",
        "12345678",
        sources["target"].as_str().unwrap(),
        &[],
    )
    .await;
    let metrika = json!({"evidence":{"metrika_landing":{
        "page_key":"fixed:catalog","url":"https://pizza.ru/kollekcii",
        "counter_id":"12345678","goal_id":null,
        "start":day(8),"end":day(2),"complete_through":day(2),
        "checked_at":Utc::now(),"visits":35,"visitors":31,"target_visits":null
    }}});
    sqlx::query(
        "insert into evaluation_imports
         (id, project_id, kind, source, tool, report_type, file_name, status, import_key,
          import_axis, entity_ids, digest, signature, meta, counts)
         values ($1,$2,'report','api','yandex_metrika','perf','Метрика: входы','imported',
                 'gate6-metrika-fixture','fixture',array[]::text[],'fixture','fixture',$3,'{}')",
    )
    .bind(uuid::Uuid::new_v4())
    .bind(project)
    .bind(sqlx::types::Json(metrika))
    .execute(&pool)
    .await
    .unwrap();

    let (status, report, _) = call(&app, "GET", &format!("{root}/report"), c, None).await;
    assert_eq!(status, StatusCode::OK, "{report:?}");
    let facts = report["page_facts"].as_array().unwrap();
    assert_eq!(facts.len(), 2, "{facts:?}");
    let fact = |source| {
        facts
            .iter()
            .find(|row| row["scope"]["source"] == source)
            .unwrap()
    };
    let entries = fact("metrika");
    assert_eq!(entries["scope"]["page_key"], "fixed:catalog");
    assert_eq!(entries["metrics"][0]["metric"], "entry_visits");
    assert_eq!(entries["metrics"][0]["value"], "35");
    assert_eq!(entries["metrics"][0]["previous"], Value::Null);
    let organic = fact("webmaster");
    assert_eq!(organic["scope"]["page_key"], "fixed:catalog");
    assert_eq!(organic["metrics"][1]["metric"], "organic_clicks");
    assert_eq!(organic["metrics"][1]["value"], "40");
    assert_eq!(organic["metrics"][1]["previous"]["value"], "32");
    let percent = organic["metrics"][1]["previous"]["percent"]
        .as_str()
        .unwrap();
    assert_eq!(percent.parse::<rust_decimal::Decimal>().unwrap(), 25.into());
    let export = report["export"].as_array().unwrap();
    assert!(
        export
            .iter()
            .any(|row| row[1] == "Входы на страницу" && row[2] == "35 · визиты")
    );
    assert!(export.iter().any(|row| row[1] == "Органические клики"
        && row[2] == "40 · клики"
        && row[3].as_str().unwrap().contains("25")));
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("{root}/report/export.csv"))
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let csv = response.into_body().collect().await.unwrap().to_bytes();
    let csv = std::str::from_utf8(&csv).unwrap();
    assert!(csv.contains("Органические клики,40 · клики"));
    assert!(csv.contains("Входы на страницу,35 · визиты"));
    // #137: the same reporting period must keep the company, selected product and
    // control product apart across the live evaluation view, report and export.
    let before_reads = active_count().await;
    for (id, path, impressions, clicks) in [
        (product, "simvol-2027-koza", 700, 21),
        (hat, "shapka-koza", 210, 14),
        (product, "simvol-2027-koza", 700, 21),
    ] {
        let uri = format!("{company_uri}?product_id={id}");
        let (status, evaluation, _) = call(&app, "GET", &uri, c, None).await;
        assert_eq!(status, StatusCode::OK, "{evaluation:?}");
        let landing = get_page(&evaluation, &format!("product:{id}"));
        let url = format!("https://pizza.ru/{path}");
        assert_eq!(landing["url"], url);
        assert_eq!(landing["totals"]["impressions"], impressions);
        assert_eq!(landing["totals"]["clicks"], clicks);

        let (status, scoped, _) =
            call(&app, "GET", &format!("{root}/report?product={id}"), c, None).await;
        assert_eq!(status, StatusCode::OK, "{scoped:?}");
        let facts = scoped["page_facts"].as_array().unwrap();
        assert_eq!(facts.len(), 1, "{facts:?}");
        let fact = &facts[0];
        assert_eq!(fact["scope"]["product_id"], id);
        assert_eq!(fact["scope"]["page_url"], url);
        assert_eq!(fact["metrics"][1]["value"], clicks.to_string());
        assert_eq!(fact["metrics"][1]["previous"], Value::Null);
        let rows = scoped["export"].as_array().unwrap();
        assert!(
            rows.iter()
                .any(|row| row[1] == "Органические клики" && row[2] == format!("{clicks} · клики"))
        );
    }
    assert_eq!(active_count().await, before_reads);
    let (_, product_report, _) = call(
        &app,
        "GET",
        &format!("{root}/report?product={product}"),
        c,
        None,
    )
    .await;
    assert!(!product_report.to_string().contains("/kollekcii"));
    let imports = active_count().await;
    let (_, same, _) = call(&app, "GET", &format!("{root}/report"), c, None).await;
    assert_eq!(same["page_facts"], report["page_facts"]);
    assert_eq!(active_count().await, imports);
    // The independently selected Passport period uses this exact URL's existing daily organic history.
    let (status, _, _) = call(
        &app,
        "PUT",
        &format!("{root}/passport-metrics/period"),
        c,
        Some(json!({"scope":product,"key":"duration","value":"7"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, passport, _) = call(
        &app,
        "PUT",
        &format!("{root}/passport-metrics/period"),
        c,
        Some(
            json!({"scope":product,"key":"change","value":(today()-Duration::days(9)).to_string()}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{passport:?}");
    let scoped = passport["scopes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["scope"] == product)
        .unwrap();
    let impressions = scoped["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["metric"] == "organic_impressions")
        .unwrap();
    assert_eq!(impressions["right"]["value"], 700.0, "{scoped:?}");
    assert!(impressions["left"].is_null());
    assert_eq!(scoped["covered"], 7);
    assert!(matches!(
        scoped["status"].as_str(),
        Some("partly_confirmed" | "fetching")
    ));
    assert_eq!(active_count().await, imports);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_reads_exact_product_and_category_periods_without_company_totals(pool: PgPool) {
    use std::collections::BTreeMap;
    let stub = MockServer::start().await;
    Mock::given(method("GET")).and(path("/management/v1/counter/12345678"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"counter":{"id":12345678,"name":"Pizza","site":"pizza.ru","time_zone_name":"Europe/Moscow"}}))).mount(&stub).await;
    Mock::given(method("GET")).and(path("/stat/v1/data")).respond_with(|req:&WireRequest| {
        let q=req.url.query_pairs().into_owned().collect::<BTreeMap<_,_>>();
        let metrics=q["metrics"].split(',').collect::<Vec<_>>();
        let hits=metrics[0]=="ym:pv:pageviews";
        let koza=q["filters"].contains("koza");
        let entry_or_hit=if hits {50} else {12};
        let users=if hits {21} else {7};
        let grouped=q.get("dimensions");
        let mut echo=json!({"ids":[12345678],"date1":q["date1"],"date2":q["date2"],"filters":q["filters"],"metrics":metrics});
        if let Some(dimension)=grouped {
            echo["dimensions"]=json!([dimension]);
            let rows=if koza {
                vec![json!({"dimensions":[{"name":"https://pizza.ru/koza?shape=red&utm_source=yandex"}],"metrics":[entry_or_hit/2,users-2]}),
                    json!({"dimensions":[{"name":"https://pizza.ru/koza?yclid=123&shape=red"}],"metrics":[entry_or_hit-entry_or_hit/2,users-1]}),
                    json!({"dimensions":[{"name":"https://pizza.ru/koza?shape=blue"}],"metrics":[99,99]})]
            } else {vec![json!({"dimensions":[{"name":"https://pizza.ru/catalog"}],"metrics":[3,2]})]};
            return ResponseTemplate::new(200).set_body_json(json!({"query":echo,"data":rows,"total_rows":rows.len(),"total_rows_rounded":false,"totals":if koza {vec![entry_or_hit+99,users+99]} else {vec![3,2]},"sampled":false,"contains_sensitive_data":false,"data_lag":60}));
        }
        if q["filters"].contains("shape=blue") {return ResponseTemplate::new(400)}
        let mut totals=if koza {vec![entry_or_hit as f64,users as f64]} else {vec![3.0,2.0]};
        if !hits {totals.extend([25.0,2.5,42.0]);}
        ResponseTemplate::new(200).set_body_json(json!({"query":echo,"totals":totals,"sampled":false,"contains_sensitive_data":false,"data_lag":60}))
    }).mount(&stub).await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (_,_,cookie)=call(&app,"POST","/api/auth/register",None,Some(json!({"email":"passport-page-periods@example.com","name":"Test","password":"very-long-password"}))).await;
    let cookie = cookie.unwrap();
    let c = Some(cookie.as_str());
    let (_, me, _) = call(&app, "GET", "/api/auth/me", c, None).await;
    let user = me["id"].as_str().unwrap().parse::<Uuid>().unwrap();
    let (_, project, _) = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name":"Shop"})),
    )
    .await;
    let project = project["id"].as_str().unwrap().parse::<Uuid>().unwrap();
    let root = format!("/api/projects/{project}");
    assert_eq!(
        call(
            &app,
            "PUT",
            &format!("{root}/profile"),
            c,
            Some(json!({"website":"https://pizza.ru/"}))
        )
        .await
        .0,
        StatusCode::OK
    );
    let (_, category, _) = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Catalog"})),
    )
    .await;
    let category = category["id"].as_str().unwrap();
    let mut ids = Vec::new();
    for name in ["Red goat", "Blue goat"] {
        let (status, product, _) = call(
            &app,
            "POST",
            &format!("{root}/products"),
            c,
            Some(json!({"name":name,"primary_category_id":category})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{product:?}");
        ids.push(product["id"].as_str().unwrap().to_owned());
    }
    let product = &ids[0];
    let other = &ids[1];
    let (status,platform,_)=call(&app,"PUT",&format!("{root}/marketing-system"),c,Some(json!({"platform":{"categories":{category:"https://pizza.ru/catalog"},"products":{product:"https://pizza.ru/koza?shape=red",other:"https://pizza.ru/koza?shape=blue"}},"infra":[],"channels":[]}))).await;
    assert_eq!(status, StatusCode::OK, "{platform:?}");
    grant(
        &pool,
        project,
        user,
        "metrika",
        "12345678",
        "https://pizza.ru/",
        &[],
    )
    .await;
    let uri = format!("{root}/passport-metrics");
    let category_scope = format!("category:{category}");
    let period_uri = format!("{uri}/period");
    for (scope, changed) in [
        (product.as_str(), today() - Duration::days(15)),
        (category_scope.as_str(), today() - Duration::days(4)),
    ] {
        for (key, value) in [
            ("duration", "7".to_owned()),
            ("change", changed.to_string()),
        ] {
            let (status, body, _) = call(
                &app,
                "PUT",
                &period_uri,
                c,
                Some(json!({"scope":scope,"key":key,"value":value})),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body:?}");
        }
    }
    for _ in 0..4 {
        if worker.run_due().await.unwrap() == 0 {
            break;
        }
    }
    let (_, data, _) = call(&app, "GET", &uri, c, None).await;
    let find_scope = |id: &str| {
        data["scopes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|scope| scope["scope"] == id)
            .unwrap()
    };
    let metric = |scope: &Value, name: &str| {
        scope["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["metric"] == name)
            .unwrap()
            .clone()
    };
    let red = find_scope(product);
    assert_eq!(red["covered"], 7, "{red:?}");
    assert_eq!(red["status"], "final", "{red:?}");
    for (name, value) in [
        ("traffic", 12.0),
        ("visitors", 7.0),
        ("pageviews", 50.0),
        ("page_users", 21.0),
        ("bounce_rate", 25.0),
        ("visit_depth", 2.5),
        ("visit_duration", 42.0),
    ] {
        let row = metric(red, name);
        assert_eq!(row["left"]["value"], value, "{row:?}");
        assert_eq!(row["right"]["value"], value, "{row:?}");
    }
    assert_eq!(metric(red, "target_visits")["phase"], "no_goal");
    let category = find_scope(&category_scope);
    assert!(
        category["covered"].as_i64().unwrap() > 0 && category["covered"].as_i64().unwrap() < 7,
        "{category:?}"
    );
    assert_eq!(metric(category, "traffic")["right"]["value"], 3.0);
    assert!(metric(find_scope(other), "traffic")["right"].is_null());
    assert!(metric(&data["company"], "traffic")["right"].is_null());
    let (_, gate4, _) = call(
        &app,
        "GET",
        &format!("{root}/evaluation/data?product_id={product}"),
        c,
        None,
    )
    .await;
    let landing = gate4["metrika_landings"]
        .as_array()
        .unwrap()
        .first()
        .unwrap();
    assert_eq!(landing["fact"]["visits"], 12, "{landing:?}");
    let (_, other_gate4, _) = call(
        &app,
        "GET",
        &format!("{root}/evaluation/data?product_id={other}"),
        c,
        None,
    )
    .await;
    let tool = other_gate4["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["tool"] == "yandex_metrika")
        .unwrap();
    assert_eq!(tool["loaded"], false);
    let imports_before: i64 = sqlx::query_scalar(
        "select count(*) from evaluation_imports where project_id=$1 and tool='yandex_metrika'",
    )
    .bind(project)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (refresh, _, _) = call(
        &app,
        "POST",
        &format!("{uri}/fetch"),
        c,
        Some(json!({"source":"metrika"})),
    )
    .await;
    assert_eq!(refresh, StatusCode::ACCEPTED);
    for _ in 0..5 {
        if worker.run_due().await.unwrap() == 0 {
            break;
        }
    }
    let imports_after: i64 = sqlx::query_scalar(
        "select count(*) from evaluation_imports where project_id=$1 and tool='yandex_metrika'",
    )
    .bind(project)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        imports_before, imports_after,
        "repeating identical scoped periods does not create new history"
    );
    // Gate 4 evidence already imported for the exact period remains visible in Passport.
    sqlx::query("delete from passport_metric_facts where project_id=$1 and scope=$2")
        .bind(project)
        .bind(format!("product:{product}"))
        .execute(&pool)
        .await
        .unwrap();
    let (_, fallback, _) = call(&app, "GET", &uri, c, None).await;
    let fallback = fallback["scopes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|scope| scope["scope"] == product.as_str())
        .unwrap();
    assert_eq!(metric(fallback, "traffic")["right"]["value"], 12.0);
    // A changed functional URL invalidates both current Passport facts and the Gate 4 loaded badge.
    sqlx::query("update company_marketing_system set platform=jsonb_set(platform,array['products',$2],to_jsonb($3::text)) where project_id=$1").bind(project).bind(product).bind("https://pizza.ru/koza?shape=green").execute(&pool).await.unwrap();
    let (_, changed, _) = call(&app, "GET", &uri, c, None).await;
    let changed = changed["scopes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|scope| scope["scope"] == product.as_str())
        .unwrap();
    assert!(metric(changed, "traffic")["right"].is_null());
    let (_, changed_gate4, _) = call(
        &app,
        "GET",
        &format!("{root}/evaluation/data?product_id={product}"),
        c,
        None,
    )
    .await;
    let tool = changed_gate4["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["tool"] == "yandex_metrika")
        .unwrap();
    assert_eq!(tool["loaded"], false);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn passport_period_patches_keep_concurrent_edits_and_isolate_scopes(pool: PgPool) {
    let stub = MockServer::start().await;
    let app = guru_http::router(state(pool.clone(), &stub.uri()));
    let (_, _, cookie) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "passport-period-patches@example.test", "name": "Test", "password": "very-long-password"})),
    )
    .await;
    let cookie = cookie.unwrap();
    let c = Some(cookie.as_str());
    let (status, project, _) = call(
        &app,
        "POST",
        "/api/projects",
        c,
        Some(json!({"name": "Period patches"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{project}");
    let project: Uuid = project["id"].as_str().unwrap().parse().unwrap();
    let root = format!("/api/projects/{project}");
    let base = format!("{root}/passport-metrics");
    let period_url = format!("{base}/period");
    let (_, category, _) = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name": "Category"})),
    )
    .await;
    let category = format!("category:{}", category["id"].as_str().unwrap());
    let (_, product, _) = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({"name": "Product"})),
    )
    .await;
    let product = product["id"].as_str().unwrap();
    let set = |scope: &str, key: &str, value: &str| {
        let app = &app;
        let url = &period_url;
        let body = json!({"scope": scope, "key": key, "value": value});
        async move {
            let (status, view, _) = call(app, "PUT", url, c, Some(body)).await;
            assert_eq!(status, StatusCode::OK, "{view}");
            view
        }
    };
    let no_op = set("", "duration", "28").await;
    assert_eq!(no_op["company"]["settings"]["duration"], "28");
    let count: i64 =
        sqlx::query_scalar("select count(*) from passport_periods where project_id = $1")
            .bind(project)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 0, "a no-op must not create a scope row");

    // Hold the first company row uncommitted until both requests contend for it.
    let mut blocker = pool.begin().await.unwrap();
    sqlx::query("insert into passport_periods (project_id, scope) values ($1, 'company')")
        .bind(project)
        .execute(&mut *blocker)
        .await
        .unwrap();
    let release = async {
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            loop {
                let blocked: i64 = sqlx::query_scalar(
                    "select count(*) from pg_stat_activity where datname = current_database()
                       and pid <> pg_backend_pid() and wait_event_type = 'Lock'
                       and query like '%passport_periods%'",
                )
                .fetch_one(&pool)
                .await
                .unwrap();
                if blocked == 2 {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("both company patches must reach PostgreSQL before the scope is unlocked");
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            tokio::join!(
                set(&category, "change", "2026-03-08"),
                set(product, "duration", "7"),
            )
        })
        .await
        .expect("category and product patches must not wait for the company scope");
        blocker.commit().await.unwrap();
    };
    let (date_reply, duration_reply, ()) = tokio::join!(
        set("", "change", "2026-03-10"),
        set("", "duration", "14"),
        release,
    );
    let expected = json!({
        "change": "2026-03-10", "duration": "14", "custom": "42",
        "from": "2026-02-24", "after": "2026-03-11",
    });
    assert_eq!(date_reply["company"]["settings"]["change"], "2026-03-10");
    assert_eq!(duration_reply["company"]["settings"]["duration"], "14");
    assert!(
        [date_reply, duration_reply]
            .iter()
            .any(|reply| reply["company"]["settings"] == expected)
    );
    let (status, view, _) = call(&app, "GET", &base, c, None).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["company"]["settings"], expected);
    let scopes = view["scopes"].as_array().unwrap();
    let find = |id: &str| &scopes.iter().find(|scope| scope["scope"] == id).unwrap()["settings"];
    assert_eq!(find(&category)["change"], "2026-03-08");
    assert_eq!(find(&category)["duration"], "28");
    assert_eq!(find(product)["change"], "");
    assert_eq!(find(product)["duration"], "7");
    assert!(stub.received_requests().await.unwrap().is_empty());
}
