//! The background jobs of the API end to end (docs/integrations/yandex.md «Direct report import», TECH.md
//! «Background jobs»): «Обновить» of a connected Direct card queues the import, the worker polls the Direct reports
//! (201/202 → again later), and the TSVs land in Gate 4 through the file import path with `source = 'api'`; and the
//! hourly cleanup job. Yandex is a wiremock stub; one fresh database per test (`sqlx::test`).

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use wiremock::matchers::{body_partial_json, body_string_contains, header as h, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const YANDEX_KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";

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
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| location.map(Value::from).unwrap_or(Value::Null));
    Res {
        status,
        cookie,
        body,
    }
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
            token_cipher: Some(
                guru_integrations::secrets::TokenCipher::from_base64(YANDEX_KEY).unwrap(),
            ),
            web_origin: "https://web.test".into(),
        },
        config: guru_http::HttpConfig {
            allow_signup: true,
            cookie_secure: false,
            cors_origins: Vec::new(),
        },
    }
}

async fn register(app: &Router, email: &str) -> String {
    let r = call(
        app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": email, "name": "Тест Тестов", "password": "очень-длинный-пароль"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    r.cookie.expect("session cookie")
}

/// A project with a site and a Direct grant bound to it (through the real OAuth flow and discovery).
async fn connected_project(app: &Router, email: &str) -> (String, String) {
    let cookie = register(app, email).await;
    let r = call(
        app,
        "POST",
        "/api/projects",
        Some(&cookie),
        Some(json!({"name": "Пиццерия"})),
    )
    .await;
    let project = r.body["id"].as_str().unwrap().to_owned();
    let r = call(
        app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        Some(&cookie),
        Some(json!({"niche": "пицца", "website": "https://pizza.ru", "geography": "Москва"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let base = format!("/api/projects/{project}/yandex/direct");
    let r = call(app, "POST", &format!("{base}/connect"), Some(&cookie), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let binding = r.cookie.unwrap();
    let url = r.body["url"].as_str().unwrap();
    let state = url
        .split(['?', '&'])
        .find_map(|kv| kv.strip_prefix("state="))
        .unwrap()
        .to_owned();
    let req = Request::builder()
        .uri(format!(
            "/api/integrations/yandex/callback?state={state}&code=dr"
        ))
        .header(header::COOKIE, format!("{cookie}; {binding}"))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let location = res.headers()[header::LOCATION].to_str().unwrap().to_owned();
    assert!(location.ends_with("result=authorized"), "{location}");
    let d = call(
        app,
        "POST",
        &format!("{base}/discover"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(d.body["view"]["state"], "connected", "{:?}", d.body);
    (cookie, project)
}

const PERF: &str = "CampaignId\tCampaignName\tAdGroupId\tAdId\tAdNetworkType\tImpressions\tClicks\tCost\tConversions\n\
    72057594037927937\tПицца · Поиск\t551\t9001\tSEARCH\t1200\t60\t3000.50\t3\n\
    72057594037927937\tПицца · Поиск\t552\t9002\tSEARCH\t800\t20\t1500\t--\n\
    7200\tПицца · ЕПК\t553\t--\tAD_NETWORK\t5000\t25\t700.25\t1\n";
const QUERIES: &str = "CampaignId\tCampaignName\tAdGroupId\tQuery\tImpressions\tClicks\tCost\tConversions\n\
    72057594037927937\tПицца · Поиск\t551\tпицца доставка\t900\t50\t2500\t3\n";

/// OAuth, the advertiser and its campaigns.
async fn mount_account(stub: &MockServer, currency: &str) {
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains("grant_type=authorization_code"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "dr-token", "refresh_token": "dr-ref", "expires_in": 3600,
            "token_type": "bearer", "scope": "direct:api"})))
        .mount(stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v5/clients"))
        .and(h("Authorization", "Bearer dr-token"))
        .respond_with(ResponseTemplate::new(200).set_body_string(format!(
            r#"{{"result":{{"Clients":[{{"ClientId":9007199254740993,"Login":"pizza-ads","Currency":"{currency}","Type":"CLIENT"}}]}}}}"#
        )))
        .mount(stub)
        .await;
    Mock::given(method("POST"))
        .and(path("/json/v501/campaigns"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"result":{"Campaigns":[{"Id":72057594037927937,"Name":"Пицца · Поиск","State":"ON","Status":"ACCEPTED","Type":"TEXT_CAMPAIGN"}]}}"#,
        ))
        .mount(stub)
        .await;
    // Discovery proves the campaign by an ad linking to the project site (legacy `directProjectAds`).
    Mock::given(method("POST"))
        .and(path("/json/v501/ads"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"result":{"Ads":[{"Id":1,"CampaignId":72057594037927937,"AdGroupId":5,"Type":"TEXT_AD","TextAd":{"Href":"https://pizza.ru/"}}]}}"#,
        ))
        .mount(stub)
        .await;
}

fn report(kind: &str) -> wiremock::MockBuilder {
    Mock::given(method("POST"))
        .and(path("/json/v501/reports"))
        .and(h("Authorization", "Bearer dr-token"))
        .and(h("skipReportHeader", "true"))
        .and(body_partial_json(
            json!({"params": {"ReportType": kind, "Format": "TSV", "IncludeVAT": "NO", "DateRangeType": "CUSTOM_DATE"}}),
        ))
}

async fn make_due(pool: &PgPool) {
    sqlx::query("update jobs set run_at = now() where status = 'queued'")
        .execute(pool)
        .await
        .unwrap();
}

async fn imports(pool: &PgPool) -> Vec<(String, String, String, Option<String>)> {
    sqlx::query_as(
        "select source, kind, status, tool from evaluation_imports order by created_at, file_name",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn direct_import_polls_reports_and_commits_through_gate4(pool: PgPool) {
    let stub = MockServer::start().await;
    mount_account(&stub, "RUB").await;
    // Direct builds the perf report first (201 + retryIn), then returns it; the query report is ready at once.
    report("AD_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(201).insert_header("retryIn", "60"))
        .up_to_n_times(1)
        .mount(&stub)
        .await;
    report("AD_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(PERF))
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(QUERIES))
        .mount(&stub)
        .await;

    // The main reports must remain checkpointed while Gallery retries a transient provider failure
    // and then waits for report generation.
    for response in [
        ResponseTemplate::new(503),
        ResponseTemplate::new(201).insert_header("retryIn", "60"),
    ] {
        report("CAMPAIGN_PERFORMANCE_REPORT")
            .and(body_partial_json(json!({"params":{"FieldNames":["CampaignId","AdNetworkType","Slot","Impressions","Clicks","Cost"]}})))
            .respond_with(response).up_to_n_times(1).mount(&stub).await;
    }
    report("CAMPAIGN_PERFORMANCE_REPORT")
        .and(body_partial_json(json!({"params":{"FieldNames":[
            "CampaignId","AdNetworkType","Slot","Impressions","Clicks","Cost"
        ],"SelectionCriteria":{"Filter":[
            {"Field":"CampaignId","Operator":"IN","Values":["72057594037927937"]}
        ]}}})))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            "CampaignId\tAdNetworkType\tSlot\tImpressions\tClicks\tCost\n\
             72057594037927937\tSEARCH\tPREMIUMBLOCK\t1985\t78\t4475.50\n\
             72057594037927937\tSEARCH\tPRODUCT_GALLERY\t15\t2\t25.00\n",
        ))
        .mount(&stub)
        .await;

    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (cookie, project) = connected_project(&app, "direct-import@example.com").await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/yandex/direct/import");

    let r = call(&app, "GET", &uri, c, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body["job"].is_null());
    assert!(r.body["updated_at"].is_null(), "«Не выполнялось»");

    // «Обновить»: one queued job; a second click returns the same one.
    let r = call(&app, "POST", &uri, c, None).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{:?}", r.body);
    assert_eq!(r.body["job"]["status"], "queued");
    let job_id = r.body["job"]["id"].clone();
    let r = call(&app, "POST", &uri, c, None).await;
    assert_eq!(
        r.body["job"]["id"], job_id,
        "one unfinished import per project"
    );

    // A stranger sees nothing.
    let other = register(&app, "direct-import-other@example.com").await;
    assert_eq!(
        call(&app, "GET", &uri, Some(&other), None).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "POST", &uri, Some(&other), None).await.status,
        StatusCode::NOT_FOUND
    );

    // First run: the perf report is pending → queued again after retryIn, not a failure.
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let r = call(&app, "GET", &uri, c, None).await;
    assert_eq!(r.body["job"]["status"], "queued");
    assert_eq!(r.body["job"]["note"], "report_pending");
    assert!(r.body["job"]["error"].is_null());
    assert!(
        imports(&pool).await.is_empty(),
        "nothing written while pending"
    );
    assert_eq!(worker.run_due().await.unwrap(), 0, "not before retryIn");

    // Second run: core responses are ready, but Gallery is temporarily unavailable.
    for reason in ["api_unavailable", "report_pending"] {
        make_due(&pool).await;
        assert_eq!(worker.run_due().await.unwrap(), 1);
        let pending = call(&app, "GET", &uri, c, None).await;
        assert_eq!(
            pending.body["job"]["status"], "queued",
            "{:?}",
            pending.body
        );
        assert_eq!(pending.body["job"]["main_reports_ready"], true);
        let gallery = pending.body["job"]["auxiliary"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["kind"] == "gallery" && row["placement"] == "yandex_search")
            .unwrap();
        assert_eq!(gallery["status"], "pending");
        assert_eq!(gallery["reason"], reason);
        assert!(imports(&pool).await.is_empty());
    }
    make_due(&pool).await;
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let requests = stub.received_requests().await.unwrap();
    let reports: Vec<Value> = requests
        .iter()
        .filter(|request| request.url.path() == "/json/v501/reports")
        .map(|request| serde_json::from_slice::<Value>(&request.body).unwrap())
        .collect();
    let query_requests = reports
        .iter()
        .filter(|request| request["params"]["ReportType"] == "SEARCH_QUERY_PERFORMANCE_REPORT")
        .count();
    assert_eq!(
        query_requests, 1,
        "a completed report is not requested again while another is pending"
    );
    let perf_names: Vec<_> = reports
        .iter()
        .filter(|request| request["params"]["ReportType"] == "AD_PERFORMANCE_REPORT")
        .map(|request| request["params"]["ReportName"].as_str().unwrap())
        .collect();
    assert_eq!(perf_names.len(), 2);
    assert_eq!(
        perf_names[0], perf_names[1],
        "the pending report keeps an identical name"
    );
    let r = call(&app, "GET", &uri, c, None).await;
    let job = &r.body["job"];
    assert_eq!(job["status"], "done", "{job:?}");
    assert_eq!(job["main_reports_ready"], true);
    let gallery = job["auxiliary"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["kind"] == "gallery" && row["placement"] == "yandex_search")
        .unwrap();
    assert_eq!(gallery["status"], "received", "{gallery:?}");
    assert!(job["note"].is_null());
    let slices: Vec<(&str, &str)> = job["imports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["slice"].as_str().unwrap(),
                i["outcome"].as_str().unwrap_or("-"),
            )
        })
        .collect();
    assert_eq!(
        slices,
        [
            ("search_perf", "imported"),
            ("rsya_perf", "imported"),
            ("search_queries", "imported")
        ]
    );
    assert!(r.body["updated_at"].is_string(), "«Последнее обновление»");
    let through = r.body["data_through"].as_str().unwrap().to_owned();
    let rows = imports(&pool).await;
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .all(|r| r.0 == "api" && r.1 == "report" && r.2 == "imported"),
        "{rows:?}"
    );
    let tools: std::collections::BTreeSet<_> = rows.iter().filter_map(|r| r.3.clone()).collect();
    assert_eq!(
        tools,
        ["yandex_rsya".to_owned(), "yandex_search".to_owned()].into()
    );

    // The registry and the snapshots are the file pipeline's: two campaigns (ids as strings), one snapshot each per
    // report; the meta says what the API request proved.
    let campaigns: Vec<(String, String, String)> = sqlx::query_as(
        "select external_id, account_id, family from evaluation_campaigns order by external_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        campaigns,
        [
            ("7200".into(), "pizza-ads".into(), "yandex_direct".into()),
            (
                "72057594037927937".into(),
                "pizza-ads".into(),
                "yandex_direct".into()
            )
        ]
    );
    let (meta,): (Value,) = sqlx::query_as(
        "select meta from evaluation_imports where tool = 'yandex_search' and report_type = 'perf'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(meta["meta"]["currency"], "RUB");
    assert_eq!(meta["meta"]["time_zone"], "Europe/Moscow");
    assert_eq!(meta["meta"]["period_end"], through);
    let snapshots: i64 = sqlx::query_scalar("select count(*) from evaluation_snapshots")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(snapshots, 3);
    let data = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/evaluation/data"),
        c,
        None,
    )
    .await;
    assert_eq!(data.status, StatusCode::OK, "{:?}", data.body);
    let tool = |name| {
        data.body["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["tool"] == name)
            .unwrap()
    };
    let search = &tool("yandex_search")["observations"][0];
    assert_eq!(search["metrics"]["impressions"], "2000", "{search:?}");
    assert_eq!(search["direct_gallery"]["impressions"], 15);
    assert_eq!(search["direct_gallery"]["clicks"], 2);
    assert_eq!(search["direct_gallery"]["spend"], "25.00");
    let rsya = &tool("yandex_rsya")["observations"][0];
    assert_eq!(rsya["metrics"]["impressions"], "5000");
    assert!(rsya.get("direct_gallery").is_none());

    // A company-registered campaign can have a proven whole-product landing. The product
    // receives that campaign's actual performance and search rows, without registry rewrites.
    let root = format!("/api/projects/{project}");
    let cat = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Пицца"})),
    )
    .await;
    assert_eq!(cat.status, StatusCode::CREATED, "{:?}", cat.body);
    let product = call(&app, "POST", &format!("{root}/products"), c,
        Some(json!({"name":"Маргарита","continuum":"pure_product","primary_category_id":cat.body["id"]}))).await;
    assert_eq!(product.status, StatusCode::CREATED, "{:?}", product.body);
    let product_id = product.body["id"].as_str().unwrap();
    let other = call(&app, "POST", &format!("{root}/products"), c,
        Some(json!({"name":"Пепперони","continuum":"pure_product","primary_category_id":cat.body["id"]}))).await;
    let other_id = other.body["id"].as_str().unwrap();
    let platform = call(&app, "PUT", &format!("{root}/marketing-system"), c,
        Some(json!({"platform":{"products":{product_id:"https://pizza.ru/margarita",other_id:"https://pizza.ru/pepperoni"}},"infra":[],"channels":[]}))).await;
    assert_eq!(platform.status, StatusCode::OK, "{:?}", platform.body);
    let campaign: uuid::Uuid = sqlx::query_scalar("select id from evaluation_campaigns where project_id=$1 and external_id='72057594037927937'")
        .bind(project.parse::<uuid::Uuid>().unwrap()).fetch_one(&pool).await.unwrap();
    assert!(
        guru_db::evaluation_landings::confirm(
            &pool,
            project.parse().unwrap(),
            campaign,
            guru_db::evaluation_landings::Confirm {
                placement: "yandex_search",
                entity_kind: "campaign",
                entity_id: "",
                page_key: &format!("product:{product_id}"),
                page_url: "https://pizza.ru/margarita",
                product_id: Some(product_id.parse().unwrap()),
                confirmed_url: "https://pizza.ru/margarita",
                parent_group: "",
                child_ads: &[]
            }
        )
        .await
        .unwrap()
    );
    let product_view = call(
        &app,
        "GET",
        &format!("{root}/evaluation/data?product_id={product_id}"),
        c,
        None,
    )
    .await;
    assert_eq!(
        product_view.status,
        StatusCode::OK,
        "{:?}",
        product_view.body
    );
    let search_tool = product_view.body["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["tool"] == "yandex_search")
        .unwrap();
    assert_eq!(search_tool["loaded"], true);
    assert_eq!(
        search_tool["observations"][0]["metrics"]["impressions"],
        "2000"
    );
    assert_eq!(search_tool["observations"][0]["product_id"], product_id);
    let query_panel = product_view.body["search"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["kind"] == "queries")
        .unwrap();
    assert!(query_panel["current"].is_object(), "{query_panel:?}");
    let import = query_panel["current"]["import"]["id"].as_str().unwrap();
    let revision = call(
        &app,
        "GET",
        &format!(
            "{root}/evaluation/search/{import}?product_id={product_id}&campaign_id={campaign}"
        ),
        c,
        None,
    )
    .await;
    assert_eq!(revision.status, StatusCode::OK, "{:?}", revision.body);
    let other_view = call(
        &app,
        "GET",
        &format!("{root}/evaluation/data?product_id={other_id}"),
        c,
        None,
    )
    .await;
    let other_search = other_view.body["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["tool"] == "yandex_search")
        .unwrap();
    assert_eq!(other_search["loaded"], false);
    assert!(other_search["observations"].as_array().unwrap().is_empty());
    let stored_product: Option<uuid::Uuid> =
        sqlx::query_scalar("select product_id from evaluation_campaigns where id=$1")
            .bind(campaign)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(stored_product.is_none());
    // The same proof also keeps the product's latest API import timestamp when the campaign
    // is already registered to the product but the API report itself is company-scoped.
    sqlx::query("update evaluation_campaigns set product_id=$1 where id=$2")
        .bind(product_id.parse::<uuid::Uuid>().unwrap())
        .bind(campaign)
        .execute(&pool)
        .await
        .unwrap();
    let assigned = call(
        &app,
        "GET",
        &format!("{root}/evaluation/data?product_id={product_id}"),
        c,
        None,
    )
    .await;
    let assigned_search = assigned.body["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["tool"] == "yandex_search")
        .unwrap();
    assert_eq!(assigned_search["loaded"], true);
    assert_eq!(
        assigned_search["last_import_at"],
        tool("yandex_search")["last_import_at"]
    );
    sqlx::query("update evaluation_campaigns set product_id=null where id=$1")
        .bind(campaign)
        .execute(&pool)
        .await
        .unwrap();

    // «Обновить» again with the same rows: history entries «Импорт выполнен, изменений нет», nothing replaced.
    call(&app, "POST", &uri, c, None).await;
    worker.run_due().await.unwrap();
    let r = call(&app, "GET", &uri, c, None).await;
    assert!(
        r.body["job"]["imports"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["outcome"] == "unchanged"),
        "{:?}",
        r.body
    );

    // Direct revised its numbers: the new import replaces the old one with history.
    stub.reset().await;
    mount_account(&stub, "RUB").await;
    report("CAMPAIGN_PERFORMANCE_REPORT")
        .and(body_partial_json(json!({"params":{"FieldNames":[
            "CampaignId","AdNetworkType","Slot","Impressions","Clicks","Cost"
        ],"SelectionCriteria":{"Filter":[
            {"Field":"CampaignId","Operator":"IN","Values":["72057594037927937"]}
        ]}}})))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            "CampaignId\tAdNetworkType\tSlot\tImpressions\tClicks\tCost\n\
             72057594037927937\tSEARCH\tPREMIUMBLOCK\t1985\t78\t4475.50\n\
             72057594037927937\tSEARCH\tPRODUCT_GALLERY\t15\t2\t25.00\n",
        ))
        .mount(&stub)
        .await;
    report("AD_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(PERF.replace("3000.50", "3100")))
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(QUERIES))
        .mount(&stub)
        .await;
    call(&app, "POST", &uri, c, None).await;
    worker.run_due().await.unwrap();
    let r = call(&app, "GET", &uri, c, None).await;
    let outcomes: Vec<&str> = r.body["job"]["imports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["outcome"].as_str().unwrap())
        .collect();
    assert_eq!(outcomes, ["updated", "unchanged", "unchanged"]);
    let superseded: i64 =
        sqlx::query_scalar("select count(*) from evaluation_imports where status = 'superseded'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(superseded, 1);

    // An account without a currency: the reports are refused by the same validation and kept as «Ошибка импорта».
    stub.reset().await;
    mount_account(&stub, "").await;
    report("AD_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(PERF.replace("1500", "1600")))
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(QUERIES.replace("2500", "2600")))
        .mount(&stub)
        .await;
    call(&app, "POST", &uri, c, None).await;
    worker.run_due().await.unwrap();
    let r = call(&app, "GET", &uri, c, None).await;
    assert!(
        r.body["job"]["imports"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["failed"] == true),
        "{:?}",
        r.body
    );
    let failed: i64 = sqlx::query_scalar(
        "select count(*) from evaluation_imports where kind = 'failed' and source = 'api'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(failed, 3);
    let latest = guru_db::evaluation::last_api_import(
        &pool,
        sqlx::query_scalar("select id from users where email = 'direct-import@example.com'")
            .fetch_one(&pool)
            .await
            .unwrap(),
        project.parse().unwrap(),
    )
    .await
    .unwrap();
    assert!(latest.is_some(), "a failure is not an update");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn oversized_direct_report_is_paged_without_losing_rows_or_repeating_ready_pages(
    pool: PgPool,
) {
    let stub = MockServer::start().await;
    mount_account(&stub, "RUB").await;
    report("AD_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(PERF))
        .expect(1)
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string("x".repeat(1024 * 1024 + 1)))
        .expect(1)
        .with_priority(9)
        .mount(&stub)
        .await;
    let header = QUERIES.lines().next().unwrap();
    let page = |from: usize, to: usize| {
        let mut text = format!("{header}\n");
        for query in from..to {
            text.push_str(&format!(
                "72057594037927937\tPizza\t551\tquery{query:05}\t1\t1\t1\t0\n"
            ));
        }
        text
    };
    let page_filter = |offset| {
        body_partial_json(
            json!({"params":{"Page":{"Offset":offset,"Limit":4000},"OrderBy":[{"Field":"CampaignId"},{"Field":"AdGroupId"},{"Field":"Query"}]}}),
        )
    };
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .and(page_filter(0))
        .respond_with(ResponseTemplate::new(200).set_body_string(page(0, 4000)))
        .expect(1)
        .with_priority(1)
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .and(page_filter(4000))
        .respond_with(ResponseTemplate::new(201).insert_header("retryIn", "30"))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .and(page_filter(4000))
        .respond_with(ResponseTemplate::new(200).set_body_string(page(4000, 4001)))
        .expect(1)
        .with_priority(2)
        .mount(&stub)
        .await;
    report("CAMPAIGN_PERFORMANCE_REPORT")
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("CampaignId\tAdNetworkType\tSlot\tImpressions\tClicks\tCost\n"),
        )
        .mount(&stub)
        .await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (cookie, project) = connected_project(&app, "direct-large-report@example.com").await;
    let uri = format!("/api/projects/{project}/yandex/direct/import");
    assert_eq!(
        call(&app, "POST", &uri, Some(&cookie), None).await.status,
        StatusCode::ACCEPTED
    );
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let queued = call(&app, "GET", &uri, Some(&cookie), None).await;
    assert_eq!(queued.body["job"]["status"], "queued", "{:?}", queued.body);
    assert!(imports(&pool).await.is_empty());
    make_due(&pool).await;
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let done = call(&app, "GET", &uri, Some(&cookie), None).await;
    assert_eq!(done.body["job"]["status"], "done", "{:?}", done.body);
    assert_eq!(done.body["job"]["note"], "partial_auxiliary");
    assert!(
        done.body["job"]["auxiliary"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["kind"] == "gallery"
                && row["status"] == "incomplete"
                && row["reason"] == "missing_gallery_row")
    );
    let count: i64 = sqlx::query_scalar("select count(*) from evaluation_rows r join evaluation_imports i on i.id=r.import_id where i.report_type='query'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(count, 4001);
    let requests = stub.received_requests().await.unwrap();
    let page_names: Vec<_> = requests
        .iter()
        .filter_map(|r| serde_json::from_slice::<Value>(&r.body).ok())
        .filter(|r| {
            r["params"]["Page"]["Offset"] == 4000
                && r["params"]["ReportType"] == "SEARCH_QUERY_PERFORMANCE_REPORT"
        })
        .map(|r| r["params"]["ReportName"].clone())
        .collect();
    assert_eq!(page_names.len(), 2);
    assert_eq!(page_names[0], page_names[1]);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn bound_direct_discovery_finds_new_campaigns_before_reports(pool: PgPool) {
    let stub = MockServer::start().await;
    mount_account(&stub, "RUB").await;
    report("AD_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(PERF))
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(QUERIES))
        .mount(&stub)
        .await;
    report("CAMPAIGN_PERFORMANCE_REPORT")
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("CampaignId\tAdNetworkType\tSlot\tImpressions\tClicks\tCost\n"),
        )
        .mount(&stub)
        .await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (cookie, project) = connected_project(&app, "direct-new-campaigns@example.com").await;
    let c = Some(cookie.as_str());
    let root = format!("/api/projects/{project}/yandex/direct");
    let r = call(&app, "POST", &format!("{root}/import"), c, None).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let before = imports(&pool).await;
    assert_eq!(before.len(), 3);
    let campaigns = Mock::given(method("POST")).and(path("/json/v501/campaigns"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "result": {"Campaigns": [
                {"Id":72057594037927937u64,"Name":"Пицца · Поиск","State":"ON","Status":"ACCEPTED","Type":"TEXT_CAMPAIGN"},
                {"Id":717673264,"Name":"Новый поиск","State":"ON","Status":"ACCEPTED","Type":"UNIFIED_CAMPAIGN","UnifiedCampaign":{"BiddingStrategy":{"Search":{"BiddingStrategyType":"AVERAGE_CPC"},"Network":{"BiddingStrategyType":"SERVING_OFF"}}}},
                {"Id":717673822,"Name":"Новые сети","State":"ON","Status":"ACCEPTED","Type":"UNIFIED_CAMPAIGN","UnifiedCampaign":{"BiddingStrategy":{"Search":{"BiddingStrategyType":"SERVING_OFF"},"Network":{"BiddingStrategyType":"AVERAGE_CPA"}}}},
                {"Id":717673999,"Name":"Другой сайт","State":"ON","Status":"ACCEPTED","Type":"TEXT_CAMPAIGN"}
            ]}
        }))).with_priority(2).mount_as_scoped(&stub).await;
    let ads = Mock::given(method("POST")).and(path("/json/v501/ads"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "result":{"Ads":[
                {"Id":1,"CampaignId":72057594037927937u64,"AdGroupId":5,"Type":"TEXT_AD","TextAd":{"Href":"https://pizza.ru/"}},
                {"Id":2,"CampaignId":717673264,"AdGroupId":6,"Type":"TEXT_AD","TextAd":{"Href":"https://pizza.ru/menu"}},
                {"Id":3,"CampaignId":717673822,"AdGroupId":7,"Type":"TEXT_AD","TextAd":{"Href":"https://pizza.ru/season"}},
                {"Id":4,"CampaignId":717673999,"AdGroupId":8,"Type":"TEXT_AD","TextAd":{"Href":"https://other.ru/"}}
            ]}
        }))).with_priority(2).mount_as_scoped(&stub).await;
    let r = call(&app, "POST", &format!("{root}/discover"), c, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(
        r.body["view"]["resource"]["campaigns"],
        json!(["717673264", "717673822", "72057594037927937"])
    );
    assert_eq!(r.body["view"]["state"], "connected");
    assert_eq!(r.body["view"]["resource"]["unverified_campaign_count"], 1);
    let r = call(&app, "POST", &format!("{root}/discover"), c, None).await;
    assert_eq!(
        r.body["view"]["resource"]["campaigns"],
        json!(["717673264", "717673822", "72057594037927937"])
    );
    assert_eq!(
        imports(&pool).await,
        before,
        "discovery preserves imported history and does not invent impressions"
    );
    let requests = stub.received_requests().await.unwrap();
    let last_inventory = requests
        .iter()
        .rev()
        .find(|request| request.url.path() == "/json/v501/campaigns")
        .unwrap();
    let body: Value = serde_json::from_slice(&last_inventory.body).unwrap();
    assert_eq!(body["params"]["SelectionCriteria"], json!({}));
    // A company landing and two product pages. Discovery can suggest a current exact page,
    // but no report or landing confirmation is created by finding campaigns.
    let project_root = format!("/api/projects/{project}");
    let category = call(
        &app,
        "POST",
        &format!("{project_root}/categories"),
        c,
        Some(json!({"name":"Season"})),
    )
    .await;
    let product = call(&app, "POST", &format!("{project_root}/products"), c, Some(json!({"name":"Season pizza","continuum":"pure_product","primary_category_id":category.body["id"]}))).await;
    let product = product.body["id"].as_str().unwrap();
    let other = call(&app, "POST", &format!("{project_root}/products"), c, Some(json!({"name":"Other pizza","continuum":"pure_product","primary_category_id":category.body["id"]}))).await;
    let other = other.body["id"].as_str().unwrap();
    let marketing = call(&app, "PUT", &format!("{project_root}/marketing-system"), c, Some(json!({"platform":{"fixed":{"catalog":"https://pizza.ru/menu"},"products":{product:"https://pizza.ru/season",other:"https://pizza.ru/other"}},"infra":[],"channels":[]}))).await;
    assert_eq!(marketing.status, StatusCode::OK, "{:?}", marketing.body);
    let registry_url = format!("{project_root}/evaluation/data");
    let registry = call(&app, "GET", &registry_url, c, None).await;
    assert_eq!(registry.status, StatusCode::OK, "{:?}", registry.body);
    let registry = registry.body["registry"].as_array().unwrap();
    let campaign_row = |external: &str| {
        registry
            .iter()
            .find(|row| row["external_id"] == external)
            .unwrap()
    };
    let search = campaign_row("717673264");
    let rsya = campaign_row("717673822");
    assert_eq!(search["direct_placements"], json!(["yandex_search"]));
    assert_eq!(rsya["direct_placements"], json!(["yandex_rsya"]));
    for row in [search, rsya] {
        assert!(row["id"].is_string());
        assert_eq!(row["account_id"], "pizza-ads");
        assert!(row["status"].is_null());
        assert!(row["last_import_at"].is_null());
        assert!(row["period_start"].is_null());
        assert_eq!(row["groups"], 1);
        assert_eq!(row["ads"], 1);
    }
    assert!(!registry.iter().any(|row| row["external_id"] == "717673999"));
    for (product_id, expected) in [(product, true), (other, false)] {
        let response = call(
            &app,
            "GET",
            &format!("{registry_url}?product_id={product_id}"),
            c,
            None,
        )
        .await;
        let rows = response.body["registry"].as_array().unwrap();
        assert_eq!(rows.iter().any(|row| row["id"] == rsya["id"]), expected);
        assert!(!rows.iter().any(|row| row["id"] == search["id"]));
    }
    let search_id = search["id"].as_str().unwrap();
    let rsya_id = rsya["id"].as_str().unwrap();
    let count: i64 =
        sqlx::query_scalar("select count(*) from evaluation_campaigns where inventory_only")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        count, 2,
        "repeated discovery preserves the same campaign identity"
    );
    // Exact API requests for reading each registry campaign. The other advertiser cannot supply a matching ID.
    for (id, ad, group, url, search_enabled) in [
        (717673264, 2, 6, "https://pizza.ru/menu", true),
        (717673822, 3, 7, "https://pizza.ru/season", false),
    ] {
        let strategies = if search_enabled {
            json!({"Search":{"BiddingStrategyType":"AVERAGE_CPC"},"Network":{"BiddingStrategyType":"SERVING_OFF"}})
        } else {
            json!({"Search":{"BiddingStrategyType":"SERVING_OFF"},"Network":{"BiddingStrategyType":"AVERAGE_CPA"}})
        };
        Mock::given(method("POST")).and(path("/json/v501/campaigns")).and(body_partial_json(json!({"params":{"SelectionCriteria":{"Ids":[id]}}})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"result":{"Campaigns":[{"Id":id,"Name":"Current","Type":"UNIFIED_CAMPAIGN","UnifiedCampaign":{"BiddingStrategy":strategies}}]}}))).with_priority(1).mount(&stub).await;
        Mock::given(method("POST")).and(path("/json/v501/ads")).and(body_partial_json(json!({"params":{"SelectionCriteria":{"CampaignIds":[id]}}})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"result":{"Ads":[{"Id":ad,"CampaignId":id,"AdGroupId":group,"Type":"TEXT_AD","TextAd":{"Href":url}}]}}))).with_priority(1).mount(&stub).await;
    }
    let company_group = uuid::Uuid::new_v4();
    let project_id = project.parse::<uuid::Uuid>().unwrap();
    sqlx::query(
        "insert into company_search_groups (project_id,id,intent) values ($1,$2,'commercial')",
    )
    .bind(project_id)
    .bind(company_group)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("insert into company_search_group_phrases (project_id,group_id,phrase_key,position) values ($1,$2,'пицца цена',1)")
        .bind(project_id).bind(company_group).execute(&pool).await.unwrap();
    let prepared = call(&app, "PUT", &format!("{project_root}/implementation/company-launch/search/{company_group}"), c,
        Some(json!({"version":0,"settings":{"headline":"Menu","ad_text":"Pizza","page_key":"fixed:catalog","strategy":"","budget":""}}))).await;
    assert_eq!(prepared.status, StatusCode::OK, "{:?}", prepared.body);
    let company_links =
        format!("{project_root}/implementation/direct-ad-links/search/{company_group}");
    let company_read = format!("{company_links}?from_direct=true");
    let no_company = call(&app, "GET", &company_read, c, None).await;
    assert_eq!(
        no_company.body["reason"], "no_confirmation",
        "{:?}",
        no_company.body
    );
    let local_group = uuid::Uuid::new_v4();
    sqlx::query("insert into product_rsya_groups (id, project_id, product_id, jtbd_key, ads) values ($1,$2,$3,'primary',$4)")
        .bind(local_group).bind(project.parse::<uuid::Uuid>().unwrap()).bind(product.parse::<uuid::Uuid>().unwrap()).bind(sqlx::types::Json(json!([{"id":"local","headings":["Pizza"],"texts":["Season"],"images":[]}]))).execute(&pool).await.unwrap();
    let group_url = format!(
        "{project_root}/implementation/direct-ad-links/rsya/{local_group}?product_id={product}"
    );
    let read_url = format!("{group_url}&from_direct=true");
    let no_confirmation = call(&app, "GET", &read_url, c, None).await;
    assert_eq!(
        no_confirmation.body["reason"], "no_confirmation",
        "{:?}",
        no_confirmation.body
    );
    let search_url = format!(
        "{project_root}/evaluation/registry/{search_id}/landings?placement=yandex_search&from_direct=true"
    );
    let rsya_url = format!(
        "{project_root}/evaluation/registry/{rsya_id}/landings?placement=yandex_rsya&from_direct=true"
    );
    let before_confirm = call(&app, "GET", &rsya_url, c, None).await;
    assert_eq!(
        before_confirm.status,
        StatusCode::OK,
        "{:?}",
        before_confirm.body
    );
    assert!(
        before_confirm.body["results"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        before_confirm.body["targets"]
            .as_array()
            .unwrap()
            .iter()
            .all(|target| target["confirmed"].is_null())
    );
    let wrong = call(
        &app,
        "PUT",
        &rsya_url,
        c,
        Some(json!({"level":"ad","entity_id":"3","page_key":format!("product:{other}")})),
    )
    .await;
    assert_eq!(
        wrong.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{:?}",
        wrong.body
    );
    for (url, ad, page) in [
        (&search_url, "2", "fixed:catalog".to_owned()),
        (&rsya_url, "3", format!("product:{product}")),
    ] {
        let confirmed = call(
            &app,
            "PUT",
            url,
            c,
            Some(json!({"level":"ad","entity_id":ad,"page_key":page})),
        )
        .await;
        assert_eq!(confirmed.status, StatusCode::OK, "{:?}", confirmed.body);
        assert!(confirmed.body["results"].as_array().unwrap().is_empty());
    }
    let company_choices = call(&app, "GET", &company_read, c, None).await;
    assert_eq!(
        company_choices.body["reason"],
        Value::Null,
        "{:?}",
        company_choices.body
    );
    assert_eq!(
        company_choices.body["candidates"].as_array().unwrap().len(),
        1
    );
    assert_eq!(company_choices.body["candidates"][0]["ad_id"], "2");
    let company_saved = call(&app,"PUT",&company_links,c,Some(json!({"local_ad":"1","selection":{"registry_id":search_id,"group_id":"6","ad_id":"2"}}))).await;
    assert_eq!(
        company_saved.status,
        StatusCode::OK,
        "{:?}",
        company_saved.body
    );
    assert_eq!(company_saved.body["ads"][0]["linked"]["ad_id"], "2");
    let choices = call(&app, "GET", &read_url, c, None).await;
    assert_eq!(choices.body["reason"], Value::Null, "{:?}", choices.body);
    let candidates = choices.body["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0]["ad_id"], "3");
    let saved=call(&app,"PUT",&group_url,c,Some(json!({"local_ad":"local","selection":{"registry_id":rsya_id,"group_id":"7","ad_id":"3"}}))).await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    assert_eq!(saved.body["ads"][0]["linked"]["ad_id"], "3");
    // Removing access makes a new read fail and excludes discovery-only rows from the registry.
    sqlx::query(
        "update oauth_accounts set access = 'forbidden' where project_id=$1 and source='direct'",
    )
    .bind(project.parse::<uuid::Uuid>().unwrap())
    .execute(&pool)
    .await
    .unwrap();
    let blocked = call(&app, "GET", &read_url, c, None).await;
    assert_eq!(
        blocked.body["reason"], "account_unavailable",
        "{:?}",
        blocked.body
    );
    let registry = call(&app, "GET", &registry_url, c, None).await;
    assert!(
        !registry.body["registry"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["id"] == rsya_id || row["id"] == search_id)
    );
    assert_eq!(imports(&pool).await, before);
    drop(ads);
    drop(campaigns);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn direct_import_uses_passport_coverage_and_reuses_the_complete_report(pool: PgPool) {
    use chrono::{Days, NaiveDate, Utc};

    let stub = MockServer::start().await;
    mount_account(&stub, "RUB").await;
    report("CAMPAIGN_PERFORMANCE_REPORT")
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("CampaignId\tAdNetworkType\tSlot\tImpressions\tClicks\tCost\n72057594037927937\tSEARCH\tOTHER\t2000\t80\t4500.50\n"),
        )
        .mount(&stub)
        .await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (cookie, project) = connected_project(&app, "direct-period@example.com").await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/yandex/direct/import");
    let project_id = project.parse().unwrap();
    let (_, last) = guru_domain::evaluation_api::direct_window(Utc::now());
    let partial = last - Days::new(4);
    let complete = last - Days::new(6);
    let save_period = |from: NaiveDate| {
        let pool = &pool;
        async move {
            guru_db::passport_periods::save(
                pool,
                project_id,
                &guru_db::passport_periods::Row {
                    scope: "company".into(),
                    change: (from - Days::new(1)).to_string(),
                    duration: "7".into(),
                    custom: String::new(),
                    from_date: (from - Days::new(8)).to_string(),
                    after_date: from.to_string(),
                },
            )
            .await
            .unwrap()
        }
    };
    let other_perf = format!("{PERF}7201\tДругой оффер\t554\t9003\tSEARCH\t100\t7\t70\t1\n");
    let other_queries = format!("{QUERIES}7201\tДругой оффер\t554\tдругой запрос\t100\t5\t50\t1\n");
    for from in [partial, complete] {
        for (kind, body) in [
            ("AD_PERFORMANCE_REPORT", other_perf.as_str()),
            ("SEARCH_QUERY_PERFORMANCE_REPORT", other_queries.as_str()),
        ] {
            report(kind)
                .and(body_partial_json(json!({"params": {"SelectionCriteria": {
                    "DateFrom": from.to_string(), "DateTo": last.to_string()
                }}})))
                .respond_with(ResponseTemplate::new(200).set_body_string(body))
                .expect(1)
                .mount(&stub)
                .await;
        }
    }

    save_period(partial).await;
    let r = call(&app, "POST", &uri, c, None).await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{:?}", r.body);
    assert_eq!(
        r.body["job"]["window"]["requested_to"],
        (last + Days::new(2)).to_string()
    );
    assert_eq!(r.body["job"]["window"]["to"], last.to_string());
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let ends: Vec<(String, String)> = sqlx::query_as(
        "select meta->'meta'->>'period_end', meta->'evidence'->>'direct_requested_end' from evaluation_imports",
    ).fetch_all(&pool).await.unwrap();
    assert_eq!(
        ends,
        vec![(last.to_string(), (last + Days::new(2)).to_string()); 3]
    );

    let evaluation = format!("/api/projects/{project}/evaluation");
    let view = call(&app, "GET", &format!("{evaluation}/data"), c, None).await;
    assert_eq!(view.status, StatusCode::OK, "{:?}", view.body);
    for (kind, first_clicks, other_clicks) in [("search", "80", "7"), ("queries", "50", "5")] {
        let panel = view.body["search"]
            .as_array()
            .unwrap()
            .iter()
            .find(|panel| panel["kind"] == kind)
            .unwrap();
        assert_eq!(panel["imports"].as_array().unwrap().len(), 2);
        let current = &panel["current"];
        let current_campaign = current["import"]["campaign_id"].as_str().unwrap();
        let expected = match current_campaign {
            "72057594037927937" => first_clicks,
            "7201" => other_clicks,
            other => panic!("unexpected Search campaign {other}"),
        };
        assert_eq!(current["import"]["from_api"], true);
        assert_eq!(current["import"]["period_start"], partial.to_string());
        assert_eq!(current["import"]["period_end"], last.to_string());
        assert_eq!(
            current["import"]["requested_period_end"],
            (last + Days::new(2)).to_string()
        );
        assert_eq!(current["levels"][0]["metrics"]["clicks"], expected);
        assert_eq!(current["levels"][0]["trend"], json!([]));
        assert_eq!(current["levels"][0]["trend_reason"], "not_confirmed");
        let other = panel["imports"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["campaign_id"] != current_campaign)
            .unwrap();
        let other_url = format!(
            "{evaluation}/search/{}?campaign_id={}",
            other["id"].as_str().unwrap(),
            other["registry_campaign_id"].as_str().unwrap()
        );
        let selected = call(&app, "GET", &other_url, c, None).await;
        assert_eq!(selected.status, StatusCode::OK, "{:?}", selected.body);
        assert_eq!(selected.body["import"]["campaign_id"], other["campaign_id"]);
        assert_eq!(
            selected.body["levels"][0]["metrics"]["clicks"],
            if expected == first_clicks {
                other_clicks
            } else {
                first_clicks
            }
        );
    }

    save_period(complete).await;
    call(&app, "POST", &uri, c, None).await;
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let r = call(&app, "GET", &uri, c, None).await;
    assert_eq!(r.body["job"]["window"]["from"], complete.to_string());
    assert_eq!(r.body["job"]["window"]["requested_to"], last.to_string());
    assert_eq!(imports(&pool).await.len(), 6);

    sqlx::query("delete from jobs where status = 'done'")
        .execute(&pool)
        .await
        .unwrap();
    call(&app, "POST", &uri, c, None).await;
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let r = call(&app, "GET", &uri, c, None).await;
    assert_eq!(r.body["job"]["note"], "reused");
    assert_eq!(imports(&pool).await.len(), 6);

    save_period(last + Days::new(2)).await;
    call(&app, "POST", &uri, c, None).await;
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let r = call(&app, "GET", &uri, c, None).await;
    assert_eq!(r.body["job"]["note"], "awaiting_period");
    assert_eq!(imports(&pool).await.len(), 6);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn direct_import_uses_distinct_scope_windows_and_retries_only_pending_window(pool: PgPool) {
    use chrono::{Days, Utc};
    use std::collections::BTreeSet;
    use uuid::Uuid;

    let stub = MockServer::start().await;
    mount_account(&stub, "RUB").await;
    let perf = PERF.replace("7200\tПицца", "72057594037927937\tПицца");
    let (_, last) = guru_domain::evaluation_api::direct_window(Utc::now());
    let company = last - Days::new(20);
    let product_start = last - Days::new(13);
    let category_start = company;
    let product_baseline = product_start - Days::new(8);
    let category_baseline = category_start - Days::new(8);
    let expected = [company, product_start, product_baseline, category_baseline]
        .into_iter()
        .map(|from| (from.to_string(), (from + Days::new(6)).to_string()))
        .collect::<BTreeSet<_>>();
    report("AD_PERFORMANCE_REPORT")
        .and(body_partial_json(
            json!({"params":{"SelectionCriteria":{"DateFrom":product_start.to_string()}}}),
        ))
        .respond_with(ResponseTemplate::new(201).insert_header("retryIn", "60"))
        .up_to_n_times(1)
        .mount(&stub)
        .await;
    report("AD_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(perf))
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(QUERIES))
        .mount(&stub)
        .await;
    report("CAMPAIGN_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string("CampaignId\tAdNetworkType\tSlot\tImpressions\tClicks\tCost\n72057594037927937\tSEARCH\tOTHER\t2000\t80\t4500.50\n"))
        .mount(&stub).await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (cookie, project) = connected_project(&app, "direct-scoped@example.com").await;
    let c = Some(cookie.as_str());
    let project_id: Uuid = project.parse().unwrap();
    let root = format!("/api/projects/{project}");
    let category = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Catalog"})),
    )
    .await;
    assert_eq!(category.status, StatusCode::CREATED, "{:?}", category.body);
    let category = category.body["id"].as_str().unwrap();
    let product = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({"name":"Goat","primary_category_id":category})),
    )
    .await;
    assert_eq!(product.status, StatusCode::CREATED, "{:?}", product.body);
    let product = product.body["id"].as_str().unwrap();
    let platform = call(&app, "PUT", &format!("{root}/marketing-system"), c, Some(json!({"platform":{"categories":{category:"https://pizza.ru/catalog"},"products":{product:"https://pizza.ru/goat"}},"infra":[],"channels":[]}))).await;
    assert_eq!(platform.status, StatusCode::OK, "{:?}", platform.body);
    let campaign = Uuid::new_v4();
    sqlx::query("insert into evaluation_campaigns(id,project_id,tool,family,account_id,external_id,name) values($1,$2,'yandex_search','yandex_direct','pizza-ads','72057594037927937','Fixture')")
        .bind(campaign).bind(project_id).execute(&pool).await.unwrap();
    for (scope, url, product_id, placement, from) in [
        ("company".to_owned(), "", None, "", company),
        (
            format!("product:{product}"),
            "https://pizza.ru/goat",
            Some(product.parse::<Uuid>().unwrap()),
            "yandex_search",
            product_start,
        ),
        (
            format!("category:{category}"),
            "https://pizza.ru/catalog",
            None,
            "yandex_rsya",
            category_start,
        ),
    ] {
        guru_db::passport_periods::save(
            &pool,
            project_id,
            &guru_db::passport_periods::Row {
                scope: scope.clone(),
                change: (from - Days::new(1)).to_string(),
                duration: "7".into(),
                custom: String::new(),
                from_date: (from - Days::new(8)).to_string(),
                after_date: from.to_string(),
            },
        )
        .await
        .unwrap();
        if !url.is_empty() {
            sqlx::query("insert into evaluation_campaign_landings(id,campaign_id,placement,entity_kind,entity_id,page_key,page_url,product_id,confirmed_url) values($1,$2,$3,'campaign','',$4,$5,$6,$5)")
                .bind(Uuid::new_v4()).bind(campaign).bind(placement).bind(scope).bind(url).bind(product_id).execute(&pool).await.unwrap();
        }
    }
    let uri = format!("{root}/yandex/direct/import");
    let first = call(&app, "POST", &uri, c, None).await;
    assert_eq!(first.status, StatusCode::ACCEPTED, "{:?}", first.body);
    let second = call(&app, "POST", &uri, c, None).await;
    assert_eq!(first.body["job"]["id"], second.body["job"]["id"]);
    let first_claims = worker.run_due().await.unwrap();
    assert!(first_claims >= 2);
    let pending = call(&app, "GET", &uri, c, None).await;
    assert_eq!(
        pending.body["job"]["status"], "queued",
        "{:?}",
        pending.body
    );
    assert_eq!(pending.body["job"]["imports"].as_array().unwrap().len(), 3);
    make_due(&pool).await;
    assert_eq!(
        first_claims + worker.run_due().await.unwrap(),
        expected.len() + 1
    );
    let done = call(&app, "GET", &uri, c, None).await;
    assert_eq!(done.body["job"]["status"], "done", "{:?}", done.body);
    let windows: BTreeSet<(String, String)> = sqlx::query_as("select distinct meta->'meta'->>'period_start',meta->'meta'->>'period_end' from evaluation_imports where status in ('imported','updated')")
        .fetch_all(&pool).await.unwrap().into_iter().collect();
    assert_eq!(windows, expected);
    let request_counts = |requests: Vec<wiremock::Request>| {
        requests
            .into_iter()
            .filter_map(|req| {
                let body: Value = serde_json::from_slice(&req.body).ok()?;
                let params = &body["params"];
                matches!(
                    params["ReportType"].as_str(),
                    Some("AD_PERFORMANCE_REPORT" | "SEARCH_QUERY_PERFORMANCE_REPORT")
                )
                .then_some((
                    params["ReportType"].as_str()?.to_owned(),
                    params["SelectionCriteria"]["DateFrom"].as_str()?.to_owned(),
                ))
            })
            .fold(std::collections::BTreeMap::new(), |mut counts, key| {
                *counts.entry(key).or_insert(0) += 1;
                counts
            })
    };
    let counts = request_counts(stub.received_requests().await.unwrap());
    assert_eq!(counts.len(), expected.len() * 2);
    assert_eq!(counts.values().sum::<usize>(), expected.len() * 2 + 1);
    let before = imports(&pool).await.len();
    call(&app, "POST", &uri, c, None).await;
    assert!(worker.run_due().await.unwrap() >= 1);
    assert_eq!(imports(&pool).await.len(), before);
    assert_eq!(
        request_counts(stub.received_requests().await.unwrap()),
        counts
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn delegated_direct_import_uses_advertiser_identity_and_currency(pool: PgPool) {
    let stub = MockServer::start().await;
    mount_account(&stub, "RUB").await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (cookie, project) = connected_project(&app, "direct-managed@example.com").await;
    let c = Some(cookie.as_str());
    let project_id: uuid::Uuid = project.parse().unwrap();
    sqlx::query(
        "update oauth_accounts set resource_id = '42', resource_owner = 'advertiser',
           resource_client_login = 'advertiser' where project_id = $1 and source = 'direct'",
    )
    .bind(project_id)
    .execute(&pool)
    .await
    .unwrap();

    stub.reset().await;
    mount_account(&stub, "RUB").await;
    // The delegated response must carry its own verified ID and currency.
    Mock::given(method("POST"))
        .and(path("/json/v501/clients"))
        .and(h("Client-Login", "advertiser"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "result": {"Clients": [{"ClientId": 42, "Login": "advertiser",
                "Currency": "KZT", "Type": "CLIENT"}]}
        })))
        .expect(2..)
        .mount(&stub)
        .await;
    report("AD_PERFORMANCE_REPORT")
        .and(h("Client-Login", "advertiser"))
        .respond_with(ResponseTemplate::new(200).set_body_string(PERF))
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .and(h("Client-Login", "advertiser"))
        .respond_with(ResponseTemplate::new(200).set_body_string(QUERIES))
        .mount(&stub)
        .await;

    report("CAMPAIGN_PERFORMANCE_REPORT")
        .and(h("Client-Login", "advertiser"))
        .respond_with(ResponseTemplate::new(200).set_body_string("CampaignId\tAdNetworkType\tSlot\tImpressions\tClicks\tCost\n72057594037927937\tSEARCH\tOTHER\t2000\t80\t4500.50\n"))
        .mount(&stub).await;

    let uri = format!("/api/projects/{project}/yandex/direct/import");
    for _ in 0..2 {
        assert_eq!(
            call(&app, "POST", &uri, c, None).await.status,
            StatusCode::ACCEPTED
        );
        assert_eq!(worker.run_due().await.unwrap(), 1);
        let r = call(&app, "GET", &uri, c, None).await;
        assert_eq!(r.body["job"]["status"], "done", "{:?}", r.body);
        assert_eq!(r.body["job"]["imports"].as_array().unwrap().len(), 3);
    }

    let accounts: Vec<String> = sqlx::query_scalar(
        "select account_id from evaluation_campaigns where project_id = $1 order by external_id",
    )
    .bind(project_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(accounts, ["advertiser", "advertiser"]);
    let identities: Vec<(String, String)> = sqlx::query_as(
        "select distinct meta->'meta'->>'account_id', meta->'meta'->>'currency'
         from evaluation_imports where project_id = $1 and status = 'imported'",
    )
    .bind(project_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(identities, [("advertiser".into(), "KZT".into())]);
    let snapshots: i64 =
        sqlx::query_scalar("select count(*) from evaluation_snapshots where project_id = $1")
            .bind(project_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(snapshots, 3);

    sqlx::query(
        "update oauth_accounts set resource_id = '43' where project_id = $1 and source = 'direct'",
    )
    .bind(project_id)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(
        call(&app, "POST", &uri, c, None).await.status,
        StatusCode::ACCEPTED
    );
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let r = call(&app, "GET", &uri, c, None).await;
    assert_eq!(r.body["job"]["status"], "failed", "{:?}", r.body);
    assert_eq!(r.body["job"]["error"], "binding_mismatch");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_tracking_reads_only_linked_campaigns_from_the_bound_account(pool: PgPool) {
    let stub = MockServer::start().await;
    mount_account(&stub, "RUB").await;
    let app = guru_http::router(state(pool.clone(), &stub.uri()));
    let (cookie, project) = connected_project(&app, "direct-tracking@example.com").await;
    let c = Some(cookie.as_str());
    let root = format!("/api/projects/{project}");
    let category = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Пицца"})),
    )
    .await;
    let products_path = format!("{root}/products");
    let add_product = |name: &str| {
        call(
            &app,
            "POST",
            &products_path,
            c,
            Some(json!({"name":name,"primary_category_id":category.body["id"]})),
        )
    };
    let first = add_product("Маргарита").await;
    let second = add_product("Пепперони").await;
    let product = first.body["id"].as_str().unwrap();
    let other = second.body["id"].as_str().unwrap();
    let project_id = project.parse::<uuid::Uuid>().unwrap();
    let product_id = product.parse::<uuid::Uuid>().unwrap();
    guru_db::metrika_company::save(
        &pool,
        project_id,
        &guru_db::metrika_company::Values {
            counter_id: Some("125".into()),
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
            id: "1200".into(),
            name: "Заказ".into(),
            counter: "125".into(),
        }),
    )
    .await
    .unwrap();

    for (account, id) in [
        ("pizza-ads", "72057594037927937"),
        ("another-account", "3200"),
        ("9007199254740993", "7200"),
    ] {
        sqlx::query(
            "insert into evaluation_campaigns
            (id, project_id, tool, family, account_id, external_id, name, product_id)
            values ($1,$2,case when $4 = '7200' then 'yandex_rsya' else 'yandex_search' end,'yandex_direct',$3,$4,'Кампания',$5)",
        )
        .bind(uuid::Uuid::new_v4())
        .bind(project_id)
        .bind(account)
        .bind(id)
        .bind(product_id)
        .execute(&pool)
        .await
        .unwrap();
    }
    stub.reset().await;
    Mock::given(method("POST"))
        .and(path("/json/v501/campaigns"))
        .and(h("Authorization", "Bearer dr-token"))
        .and(body_partial_json(json!({
            "method":"get", "params":{"SelectionCriteria":{"Ids":[72057594037927937_u64]}}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"result":{"Campaigns":[{
            "Id":72057594037927937_u64, "Type":"UNIFIED_CAMPAIGN",
            "UnifiedCampaign":{"CounterIds":{"Items":[125]},
               "BiddingStrategy":{"Search":{"BiddingStrategyType":"AVERAGE_CPA","AverageCpa":{"GoalId":900}},
                                  "Network":{"BiddingStrategyType":"SERVING_OFF"}}}
        }]}})))
        .expect(1)
        .mount(&stub).await;

    let path = |id| format!("{root}/products/{id}/traffic-readiness/yandex/direct-tracking");
    let result = call(&app, "GET", &path(product), c, None).await;
    assert_eq!(result.status, StatusCode::OK, "{:?}", result.body);
    assert_eq!(result.body["state"], "checked");
    assert_eq!(result.body["skipped"], 2);
    assert_eq!(
        result.body["omissions"],
        json!([
            {"campaign_id":"3200","reason":"different_account"},
            {"campaign_id":"7200","reason":"missing_from_passport"}
        ])
    );
    assert_eq!(
        result.body["campaigns"],
        json!([{
            "campaign_id":"72057594037927937",
            "counter":{"expected":"125","actual":["125"],"state":"match"},
            "goal":{"expected":"1200","actual":["900"],"state":"mismatch"}
        }])
    );
    stub.verify().await;
    stub.reset().await;
    mount_account(&stub, "RUB").await;
    sqlx::query(
        "insert into evaluation_campaigns
        (id, project_id, tool, family, account_id, external_id, name, product_id)
        values ($1,$2,'yandex_rsya','yandex_direct','pizza-ads','7300','Недоступная',$3)",
    )
    .bind(uuid::Uuid::new_v4())
    .bind(project_id)
    .bind(product_id)
    .execute(&pool)
    .await
    .unwrap();
    Mock::given(method("POST"))
        .and(wiremock::matchers::path("/json/v501/campaigns"))
        .and(body_partial_json(json!({
            "params":{"SelectionCriteria":{},"Page":{"Limit":500,"Offset":0}}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"result":{"Campaigns":[
            {"Id":7200,"Name":"РСЯ","State":"ON","Status":"ACCEPTED","Type":"UNIFIED_CAMPAIGN"},
            {"Id":72057594037927937_u64,"Name":"Поиск","State":"ON","Status":"ACCEPTED","Type":"UNIFIED_CAMPAIGN"}
        ]}}))).with_priority(1).expect(1).mount(&stub).await;
    Mock::given(method("POST"))
        .and(wiremock::matchers::path("/json/v501/campaigns"))
        .and(body_partial_json(json!({
            "params":{"SelectionCriteria":{"Ids":[7200,72057594037927937_u64]},
                "UnifiedCampaignFieldNames":["CounterIds","BiddingStrategy","PackageBiddingStrategy"]}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"result":{"Campaigns":[
            {"Id":7200,"Type":"UNIFIED_CAMPAIGN","UnifiedCampaign":{"CounterIds":{"Items":[125]}}},
            {"Id":72057594037927937_u64,"Type":"UNIFIED_CAMPAIGN","UnifiedCampaign":{"CounterIds":{"Items":[125]}}}
        ]}}))).with_priority(1).expect(1).mount(&stub).await;
    Mock::given(method("POST")).and(wiremock::matchers::path("/json/v501/ads"))
        .and(body_partial_json(json!({
            "params":{"SelectionCriteria":{"CampaignIds":[7200,72057594037927937_u64]}}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"result":{"Ads":[
            {"Id":1,"CampaignId":72057594037927937_u64,"AdGroupId":5,"Type":"TEXT_AD","TextAd":{"Href":"https://pizza.ru/"}},
            {"Id":2,"CampaignId":7200,"AdGroupId":6,"Type":"TEXT_AD","TextAd":{"Href":"https://pizza.ru/menu"}}
        ]}}))).with_priority(1).expect(1).mount(&stub).await;
    let discovery = call(
        &app,
        "POST",
        &format!("{root}/yandex/direct/discover"),
        c,
        None,
    )
    .await;
    assert_eq!(discovery.status, StatusCode::OK, "{:?}", discovery.body);
    assert_eq!(
        discovery.body["view"]["resource"]["campaigns"],
        json!(["7200", "72057594037927937"])
    );
    // The Gate 2 check keeps its short per-project cooldown between reads.
    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
    let refreshed = call(&app, "GET", &path(product), c, None).await;
    assert_eq!(refreshed.status, StatusCode::OK, "{:?}", refreshed.body);
    assert_eq!(
        refreshed.body["campaigns"].as_array().unwrap().len(),
        2,
        "{:?}",
        refreshed.body
    );
    assert_eq!(refreshed.body["campaigns"][0]["campaign_id"], "7200");
    assert_eq!(
        refreshed.body["omissions"],
        json!([
            {"campaign_id":"3200","reason":"different_account"},
            {"campaign_id":"7300","reason":"missing_from_passport"}
        ])
    );
    let other = call(&app, "GET", &path(other), c, None).await;
    assert_eq!(other.body["state"], "no_campaign");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn direct_import_refusals_and_provider_failures(pool: PgPool) {
    let stub = MockServer::start().await;
    mount_account(&stub, "RUB").await;
    report("AD_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string("Campaign\tOops\n1\t2\n"))
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(QUERIES))
        .mount(&stub)
        .await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );

    // Without the OAuth application the import is not configured.
    let plain = guru_http::router(guru_http::AppState {
        integrations: Default::default(),
        ..self::state(pool.clone(), &stub.uri())
    });
    let (cookie, project) = connected_project(&app, "direct-refusals@example.com").await;
    let c = Some(cookie.as_str());
    let uri = format!("/api/projects/{project}/yandex/direct/import");
    let r = call(&plain, "POST", &uri, c, None).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.body["error"]["code"], "not_configured");

    // A report of the wrong shape: retried (api_schema), never written.
    call(&app, "POST", &uri, c, None).await;
    worker.run_due().await.unwrap();
    let r = call(&app, "GET", &uri, c, None).await;
    assert_eq!(r.body["job"]["status"], "queued");
    assert_eq!(r.body["job"]["error"], "api_schema");
    assert!(imports(&pool).await.is_empty());
    // Retries run out: failed for good, «автоматические повторы исчерпаны».
    for _ in 0..5 {
        make_due(&pool).await;
        worker.run_due().await.unwrap();
    }
    let r = call(&app, "GET", &uri, c, None).await;
    assert_eq!(r.body["job"]["status"], "failed");
    assert_eq!(r.body["job"]["exhausted"], true);

    // A refused grant fails at once (no retry) and the card asks to authorize again.
    sqlx::query("update oauth_accounts set status = 'reauthorize'")
        .execute(&pool)
        .await
        .unwrap();
    let r = call(&app, "POST", &uri, c, None).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["code"], "authorization_revoked");
    sqlx::query("update oauth_accounts set status = 'authorized'")
        .execute(&pool)
        .await
        .unwrap();
    call(&app, "POST", &uri, c, None).await;
    sqlx::query("update oauth_accounts set status = 'reauthorize'")
        .execute(&pool)
        .await
        .unwrap();
    worker.run_due().await.unwrap();
    let r = call(&app, "GET", &uri, c, None).await;
    assert_eq!(
        (
            &r.body["job"]["status"],
            &r.body["job"]["error"],
            &r.body["job"]["exhausted"]
        ),
        (
            &json!("failed"),
            &json!("authorization_revoked"),
            &json!(false)
        )
    );

    // A changed site unbinds the advertiser: «Обновить» is refused until it is found again.
    sqlx::query("update oauth_accounts set status = 'authorized'")
        .execute(&pool)
        .await
        .unwrap();
    let r = call(
        &app,
        "PUT",
        &format!("/api/projects/{project}/profile"),
        c,
        Some(json!({"niche": "пицца", "website": "https://other.ru", "geography": "Москва"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT, "If-Match 0 is stale now");
    let version = call(
        &app,
        "GET",
        &format!("/api/projects/{project}/profile"),
        c,
        None,
    )
    .await
    .body["version"]
        .to_string();
    let req = Request::builder()
        .method("PUT")
        .uri(format!("/api/projects/{project}/profile"))
        .header(header::COOKIE, &cookie)
        .header(header::IF_MATCH, version)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"niche": "пицца", "website": "https://other.ru", "geography": "Москва"})
                .to_string(),
        ))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(req).await.unwrap().status(),
        StatusCode::OK
    );
    let r = call(&app, "POST", &uri, c, None).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"]["code"], "binding_required");
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn cleanup_job_runs_hourly(pool: PgPool) {
    let state = state(pool.clone(), "http://127.0.0.1:9");
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    guru_http::jobs::schedule_maintenance(&pool).await.unwrap();
    guru_http::jobs::schedule_maintenance(&pool).await.unwrap();
    let n: i64 = sqlx::query_scalar("select count(*) from jobs where kind = 'cleanup'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1, "scheduled once");
    // An old finished job goes; the cleanup itself comes back in an hour.
    let old = guru_jobs::enqueue(&pool, &guru_jobs::NewJob::new("old", json!({})))
        .await
        .unwrap()
        .job;
    sqlx::query(
        "update jobs set status = 'done', finished_at = now() - interval '31 days' where id = $1",
    )
    .bind(old.id)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(worker.run_due().await.unwrap(), 1);
    let (status, attempts, minutes): (String, i32, f64) = sqlx::query_as(
        "select status, attempts, extract(epoch from run_at - now())::float8 / 60 from jobs where kind = 'cleanup'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((status.as_str(), attempts), ("queued", 0));
    assert!((59.0..=60.5).contains(&minutes), "{minutes}");
    assert!(guru_jobs::get(&pool, old.id).await.unwrap().is_none());
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn direct_import_keeps_selected_goal_and_all_goal_results_separate(pool: PgPool) {
    use chrono::{Days, Duration, Utc};
    use guru_db::oauth_accounts::{Binding, NewGrant, bind_resource, replace};
    use guru_integrations::secrets::{TokenCipher, aad};
    use uuid::Uuid;

    let stub = MockServer::start().await;
    mount_account(&stub, "RUB").await;
    report("CAMPAIGN_PERFORMANCE_REPORT")
        .and(body_partial_json(json!({"params":{"FieldNames":[
            "CampaignId","AdNetworkType","Slot","Impressions","Clicks","Cost"
        ]}})))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("CampaignId\tAdNetworkType\tSlot\tImpressions\tClicks\tCost\n72057594037927937\tSEARCH\tOTHER\t800\t20\t400\n"),
        )
        .mount(&stub)
        .await;
    let state = state(pool.clone(), &stub.uri());
    let app = guru_http::router(state.clone());
    let worker = guru_jobs::Worker::new(
        pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state),
    );
    let (cookie, project) = connected_project(&app, "direct-selected-goal@example.com").await;
    let c = Some(cookie.as_str());
    let user: Uuid = call(&app, "GET", "/api/auth/me", c, None).await.body["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let project_id: Uuid = project.parse().unwrap();
    let counter = "105213127";
    let access = Uuid::now_v7();
    let cipher = TokenCipher::from_base64(YANDEX_KEY).unwrap();
    replace(
        &pool,
        &NewGrant {
            id: access,
            project_id,
            source: "metrika",
            connected_by: user,
            client_id: "test-client",
            account_id: "1",
            login: "metrika-owner",
            role: "CLIENT",
            representative: "",
            scopes: "metrika:read",
            access_token: &cipher.seal("metrika-token", &aad(access.as_bytes(), "access")),
            refresh_token: &cipher.seal("refresh", &aad(access.as_bytes(), "refresh")),
            expires_at: Utc::now() + Duration::hours(1),
        },
    )
    .await
    .unwrap();
    bind_resource(
        &pool,
        access,
        &Binding {
            resource_id: counter,
            name: "Пиццерия",
            owner: "metrika-owner",
            target: "https://pizza.ru/",
            client_login: None,
            campaigns: &[],
            direct_campaign_status: None,
            direct_registry: &[],
        },
    )
    .await
    .unwrap();
    let (_, last) = guru_domain::evaluation_api::direct_window(Utc::now());
    let from = last - Days::new(6);
    guru_db::passport_periods::save(
        &pool,
        project_id,
        &guru_db::passport_periods::Row {
            scope: "company".into(),
            change: (from - Days::new(1)).to_string(),
            duration: "7".into(),
            custom: String::new(),
            from_date: (from - Days::new(8)).to_string(),
            after_date: from.to_string(),
        },
    )
    .await
    .unwrap();
    let perf = "CampaignId\tCampaignName\tAdGroupId\tAdId\tAdNetworkType\tImpressions\tClicks\tCost\tConversions\n\
        72057594037927937\tПицца · ЕПК\t551\t9001\tAD_NETWORK\t1200\t60\t1000\t8\n\
        72057594037927937\tПицца · ЕПК\t552\t9002\tSEARCH\t800\t20\t400\t3\n\
        7200\tДругой оффер\t553\t9003\tAD_NETWORK\t100\t5\t50\t1\n";
    report("AD_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(perf))
        .expect(4)
        .mount(&stub)
        .await;
    report("SEARCH_QUERY_PERFORMANCE_REPORT")
        .respond_with(ResponseTemplate::new(200).set_body_string(QUERIES))
        .expect(4)
        .mount(&stub)
        .await;
    const OLD: &str = "485607064";
    const NEW: &str = "485607065";
    for (goal, tsv) in [
        (
            OLD,
            "CampaignId\tAdNetworkType\tConversions_485607064_LC\n\
            72057594037927937\tAD_NETWORK\t2\n72057594037927937\tSEARCH\t0\n",
        ),
        (
            NEW,
            "CampaignId\tAdNetworkType\tConversions\n72057594037927937\tAD_NETWORK\t8\n",
        ),
    ] {
        report("CAMPAIGN_PERFORMANCE_REPORT")
            .and(body_partial_json(json!({
                "params":{
                    "Goals":[goal], "AttributionModels":["LC"],
                    "SelectionCriteria":{"DateFrom":from.to_string(),"DateTo":last.to_string(),"Filter":[
                        {"Field":"CampaignId","Operator":"IN","Values":["72057594037927937"]}
                    ]}
                }
            })))
            .respond_with(ResponseTemplate::new(200).set_body_string(tsv))
            .expect(if goal == OLD { 2 } else { 1 })
            .mount(&stub).await;
    }

    let root = format!("/api/projects/{project}");
    let refresh = || async {
        let reply = call(
            &app,
            "POST",
            &format!("{root}/yandex/direct/import"),
            c,
            None,
        )
        .await;
        assert_eq!(reply.status, StatusCode::ACCEPTED, "{:?}", reply.body);
        assert_eq!(worker.run_due().await.unwrap(), 1);
    };
    let choose = |goal: &'static str| {
        let pool = &pool;
        async move {
            guru_db::metrika_company::save(
                pool,
                project_id,
                &guru_db::metrika_company::Values {
                    counter_id: Some(counter.into()),
                    primary_goal_id: Some(goal.into()),
                    primary_goal_name: Some("Покупка".into()),
                    primary_goal_counter: Some(counter.into()),
                    primary_goal_state: Some("works".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        }
    };
    let evaluation = || async {
        let result = call(&app, "GET", &format!("{root}/evaluation/data"), c, None).await;
        assert_eq!(result.status, StatusCode::OK, "{:?}", result.body);
        result.body
    };
    let observation = |body: &Value, tool: &str, external_id: &str| {
        body["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["tool"] == tool)
            .unwrap()["observations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["external_id"] == external_id)
            .unwrap()
            .clone()
    };
    let campaign = "72057594037927937";
    refresh().await;
    choose(OLD).await;
    refresh().await;
    let body = evaluation().await;
    let rsya = observation(&body, "yandex_rsya", campaign);
    assert_eq!(rsya["metrics"]["conversions"], "8", "{rsya:?}");
    assert_eq!(rsya["metrics"]["spend"], "1000");
    assert_eq!(rsya["selected_goal"]["result"]["selection"]["goal_id"], OLD);
    assert_eq!(rsya["selected_goal"]["result"]["attribution"], "LC");
    assert_eq!(rsya["selected_goal"]["result"]["conversions"], "2");
    assert_eq!(rsya["selected_goal"]["cpa"], "500");
    let search = observation(&body, "yandex_search", campaign);
    assert_eq!(search["selected_goal"]["result"]["conversions"], "0");
    assert!(search["selected_goal"]["cpa"].is_null());
    assert!(observation(&body, "yandex_rsya", "7200")["selected_goal"].is_null());

    // A repeat uses the same enriched import receipt. A changed confirmed goal fetches again.
    refresh().await;
    choose(NEW).await;
    let unsynced = observation(&evaluation().await, "yandex_rsya", campaign);
    assert_eq!(
        unsynced["selected_goal"]["result"]["selection"]["goal_id"],
        NEW
    );
    assert!(unsynced["selected_goal"]["cpa"].is_null());
    refresh().await;
    let partial = call(
        &app,
        "GET",
        &format!("{root}/yandex/direct/import"),
        c,
        None,
    )
    .await;
    assert_eq!(partial.body["job"]["note"], "partial_auxiliary");
    assert!(
        partial.body["job"]["auxiliary"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["kind"] == "goal"
                && row["goal_id"] == NEW
                && row["status"] == "incomplete"
                && row["reason"] == "missing_goal_column")
    );
    assert!(
        partial.body["job"]["auxiliary"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["kind"] == "gallery" && row["status"] == "received")
    );
    let body = evaluation().await;
    let rsya = observation(&body, "yandex_rsya", campaign);
    assert_eq!(rsya["metrics"]["conversions"], "8");
    assert!(rsya["selected_goal"]["result"]["conversions"].is_null());
    assert!(rsya["selected_goal"]["cpa"].is_null());
    assert!(body["history"].as_array().unwrap().iter().any(|entry| {
        entry["status"] == "superseded"
            && entry["tool"] == "yandex_rsya"
            && entry["direct_goals"][0]["selection"]["goal_id"] == OLD
            && entry["direct_goals"][0]["conversions"] == "2"
    }));

    // The product's reviewed goal wins when this registry campaign belongs to the product.
    let category = call(
        &app,
        "POST",
        &format!("{root}/categories"),
        c,
        Some(json!({"name":"Пицца"})),
    )
    .await;
    assert_eq!(category.status, StatusCode::CREATED, "{:?}", category.body);
    let product = call(
        &app,
        "POST",
        &format!("{root}/products"),
        c,
        Some(json!({
            "name":"Маргарита", "primary_category_id":category.body["id"]
        })),
    )
    .await;
    assert_eq!(product.status, StatusCode::CREATED, "{:?}", product.body);
    let product_id: Uuid = product.body["id"].as_str().unwrap().parse().unwrap();
    let product_key = product_id.to_string();
    let product_url = "https://pizza.ru/margherita";
    let action = "Заказать";
    let goal_name = "Покупка пиццы";
    let marketing = call(
        &app,
        "PUT",
        &format!("{root}/marketing-system"),
        c,
        Some(json!({
            "platform":{"products":{(product_key.clone()):product_url}}, "channels":[], "infra":[]
        })),
    )
    .await;
    assert_eq!(marketing.status, StatusCode::OK, "{:?}", marketing.body);
    use guru_domain::{
        product_traffic::{LANDING_ID, Route},
        product_yandex::{self, METRIKA_ID},
    };
    guru_db::product_services::set_route(
        &pool,
        project_id,
        product_id,
        LANDING_ID,
        Route::Website.key(),
    )
    .await
    .unwrap();
    guru_db::product_yandex::save_values(
        &pool,
        project_id,
        product_id,
        &guru_db::product_yandex::Values {
            main_action: Some(action.into()),
            ..Default::default()
        },
        false,
    )
    .await
    .unwrap();
    guru_db::product_yandex::save_goal(
        &pool,
        project_id,
        product_id,
        Some(&guru_db::product_yandex::Goal {
            id: OLD.into(),
            name: goal_name.into(),
            counter: counter.into(),
        }),
    )
    .await
    .unwrap();
    let fingerprint = product_yandex::fingerprint(
        METRIKA_ID,
        "goal",
        &product_yandex::Source {
            product_id: &product_key,
            route: Route::Website,
            url: product_url,
            counter_id: counter,
            main_action: action,
            goal_id: OLD,
            goal_name,
            goal_counter: counter,
            ..Default::default()
        },
    );
    guru_db::product_yandex::save_review(
        &pool,
        project_id,
        product_id,
        METRIKA_ID,
        "goal",
        "passed",
        &fingerprint,
    )
    .await
    .unwrap();
    sqlx::query("update evaluation_campaigns set product_id = $1 where project_id = $2 and external_id = $3")
        .bind(product_id).bind(project_id).bind(campaign).execute(&pool).await.unwrap();
    refresh().await;
    let product_view = call(
        &app,
        "GET",
        &format!("{root}/evaluation/data?product_id={product_key}"),
        c,
        None,
    )
    .await;
    assert_eq!(
        product_view.status,
        StatusCode::OK,
        "{:?}",
        product_view.body
    );
    let rsya = observation(&product_view.body, "yandex_rsya", campaign);
    assert_eq!(
        rsya["selected_goal"]["result"]["selection"]["goal_id"], OLD,
        "{rsya:?}"
    );
    assert_eq!(
        rsya["selected_goal"]["result"]["selection"]["product_id"],
        product_key
    );
    assert_eq!(rsya["selected_goal"]["cpa"], "500");
    assert!(observation(&evaluation().await, "yandex_rsya", campaign)["selected_goal"].is_null());
}
