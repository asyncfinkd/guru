#![cfg(not(target_arch = "wasm32"))]

//! Deterministic transport regressions for error responses and cookie handling.
use guru_api_client::{ApiClient, ApiError, contracts::*};
use serde_json::json;
use wiremock::matchers::{body_bytes, body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};
const ID: &str = "00000000-0000-4000-8000-000000000001";
fn me_body() -> serde_json::Value {
    json!({"id": ID, "email": "fixture@example.test", "name": "Тест", "role": "user"})
}

#[tokio::test]
async fn cookie_and_wire_headers_and_empty_logout() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/auth/login"))
        .and(header("content-type", "application/json"))
        .and(body_json(
            json!({"email":"fixture@example.test","password":"synthetic-only"}),
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header(
                    "set-cookie",
                    "session=fixture; Path=/; HttpOnly; SameSite=Lax",
                )
                .set_body_json(me_body()),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/auth/me"))
        .and(header("cookie", "session=fixture"))
        .respond_with(ResponseTemplate::new(200).set_body_json(me_body()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/projects"))
        .and(query_param("include_archived", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PATCH")).and(path(format!("/api/projects/{ID}"))).and(header("if-match", "8")).and(body_json(json!({"name":"Новый","lifecycle_status":null}))).respond_with(ResponseTemplate::new(409).set_body_json(json!({"error":{"code":"version_conflict","message":"Изменилось","details":{"current":{"version":9}}}}))).expect(1).mount(&server).await;
    Mock::given(method("POST"))
        .and(path("/api/auth/logout"))
        .and(header("cookie", "session=fixture"))
        .respond_with(
            ResponseTemplate::new(204)
                .insert_header("set-cookie", "session=; Path=/; Max-Age=0; HttpOnly"),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client = ApiClient::new(&server.uri()).unwrap();
    let me = client
        .login(&LoginRequest {
            email: "fixture@example.test".into(),
            password: "synthetic-only".into(),
        })
        .await
        .unwrap();
    assert_eq!(me, client.clone().me().await.unwrap());
    assert!(client.list_projects(true).await.unwrap().is_empty());
    let err = client
        .update_project(
            ID.parse().unwrap(),
            8,
            &UpdateProjectRequest {
                name: Some("Новый".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(err.status(), Some(409));
    assert_eq!(err.code(), Some("version_conflict"));
    assert_eq!(err.details().unwrap()["current"]["version"], 9);
    client.logout().await.unwrap();
}

#[tokio::test]
async fn http_errors_preserve_status_and_error_envelope() {
    for (status, code) in [
        (401, "unauthenticated"),
        (403, "signup_disabled"),
        (404, "not_found"),
        (422, "validation_failed"),
        (428, "precondition_required"),
        (429, "busy"),
        (500, "internal"),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("GET")).and(path("/api/auth/me")).respond_with(ResponseTemplate::new(status).set_body_json(json!({"error":{"code":code,"message":"Тест","details":{"field":"name","retry_after":7}}})).insert_header("retry-after", "11")).mount(&server).await;
        let err = ApiClient::new(&server.uri())
            .unwrap()
            .me()
            .await
            .unwrap_err();
        assert_eq!(err.status(), Some(status));
        assert_eq!(err.code(), Some(code));
        assert_eq!(err.server_message(), Some("Тест"));
        assert_eq!(err.details().unwrap()["field"], "name");
        assert_eq!(err.retry_after_seconds(), Some(7));
        assert_eq!(err.is_unauthenticated(), status == 401);
    }
}

#[tokio::test]
async fn malformed_and_non_json_responses_keep_error_kind() {
    let server = MockServer::start().await;
    Mock::given(path("/api/auth/me"))
        .respond_with(
            ResponseTemplate::new(503)
                .set_body_string("proxy unavailable")
                .insert_header("retry-after", "9"),
        )
        .mount(&server)
        .await;
    let client = ApiClient::new(&server.uri()).unwrap();
    let err = client.me().await.unwrap_err();
    assert_eq!(err.status(), Some(503));
    assert_eq!(err.body(), None);
    assert_eq!(err.retry_after_seconds(), Some(9));
    server.reset().await;
    Mock::given(path("/api/auth/me"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"email":"missing required fields"})),
        )
        .mount(&server)
        .await;
    assert!(matches!(
        client.me().await.unwrap_err(),
        ApiError::Decode { status: 200, .. }
    ));
    server.reset().await;
    Mock::given(path("/api/auth/me"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    assert_eq!(
        client.me().await.unwrap_err(),
        ApiError::UnexpectedStatus {
            expected: 200,
            actual: 204
        }
    );
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let disconnected =
        ApiClient::new(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
    drop(listener);
    assert!(matches!(
        disconnected.me().await.unwrap_err(),
        ApiError::Transport { .. }
    ));
}

#[tokio::test]
async fn attachment_preserves_original_json_and_optional_header() {
    let server = MockServer::start().await;
    let endpoint = format!("/api/projects/{ID}/export/gates/analytics");
    let body = format!(
        "{{\n  \"format\": \"guru-gate-export-v1\",\n  \"exported_at\": \"2026-01-01T00:00:00Z\",\n  \"project\": {{\"id\":\"{ID}\",\"name\":\"Тест\"}},\n  \"gate\": {{\"slug\":\"analytics\",\"number\":1,\"title\":\"Аналитика\"}},\n  \"content\": [],\n  \"structure\": null\n}}"
    );
    Mock::given(method("GET"))
        .and(path(&endpoint))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(body.as_bytes(), "application/json")
                .insert_header(
                    "content-disposition",
                    "attachment; filename=\"analytics.json\"",
                ),
        )
        .expect(1)
        .mount(&server)
        .await;
    let api = ApiClient::new(&server.uri()).unwrap();
    let id = ID.parse().unwrap();
    let attachment = api.export_gate(id, GateSlug::Analytics).await.unwrap();
    assert_eq!(attachment.bytes, body.as_bytes());
    assert_eq!(attachment.data.project.id, id);
    assert_eq!(
        attachment.content_disposition.as_deref(),
        Some("attachment; filename=\"analytics.json\"")
    );
    server.reset().await;
    Mock::given(path(&endpoint))
        .respond_with(ResponseTemplate::new(200).set_body_raw("{}", "application/json"))
        .mount(&server)
        .await;
    assert!(matches!(
        api.export_gate(id, GateSlug::Analytics).await.unwrap_err(),
        ApiError::Decode { status: 200, .. }
    ));
}

#[tokio::test]
async fn image_upload_sends_the_raw_file_and_its_name() {
    let server = MockServer::start().await;
    let file = vec![0x89, b'P', b'N', b'G', 0, 0xff];
    let value = format!("/api/projects/{ID}/site-images/{ID}#photo");
    Mock::given(method("POST"))
        .and(path(format!("/api/projects/{ID}/site-images")))
        .and(query_param("name", "Фото & 1.png"))
        .and(header("content-type", "application/octet-stream"))
        .and(body_bytes(file.clone()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": value})))
        .expect(1)
        .mount(&server)
        .await;
    let uploaded = ApiClient::new(&server.uri())
        .unwrap()
        .upload_site_image(ID.parse().unwrap(), "Фото & 1.png", file)
        .await
        .unwrap();
    assert_eq!(uploaded.value, value);
}

/// Answers that need a public page or a passed crawl, so no local journey gets
/// them: the values are what the Axum DTOs serialize.
#[test]
fn traffic_answers_that_need_a_public_site_decode() {
    let evidence: PageGoalEvidence = serde_json::from_value(serde_json::json!({
        "draft": {"name": "Каталог", "path": "/catalog"},
        "expression": "^https?://shop\\.example/catalog(?:\\?.*)?$",
        "counter": "3001", "target": "https://shop.example/", "grant_id": Uuid::nil(),
        "goal_id": "501", "pending_goal_id": null, "goal_name": "Каталог",
        "condition_type": "regexp", "condition_url": null,
        "checked_at": "2026-12-21T18:00:00.123456Z", "status": "waiting",
        "error": null, "negative": null,
        "positive": {
            "id": Uuid::nil(), "url": "https://shop.example/catalog", "positive": true,
            "started_at": "2026-12-21T17:58:00Z", "checked_at": "2026-12-21T18:00:00Z",
            "hit_at": "2026-12-21T20:59:00", "first_seen_at": "2026-12-21T18:00:00Z",
            "reaches": 1, "error": null
        }
    }))
    .unwrap();
    let test = evidence.positive.unwrap();
    assert_eq!(test.hit_at.as_deref(), Some("2026-12-21T20:59:00"));
    assert_eq!(test.reaches, Some(1));

    let batch: CompanyRecrawlBatch = serde_json::from_value(serde_json::json!({
        "results": [{
            "url": "https://shop.example/", "reused": true, "error": null,
            "task": {"task_id": Uuid::nil(), "status": "queued"}
        }]
    }))
    .unwrap();
    assert_eq!(
        batch.results[0].task.as_ref().unwrap().status,
        ProductWebmasterRecrawlStatus::Queued
    );

    let certificate: SiteCheckUrlCertificate = serde_json::from_value(serde_json::json!({
        "url": "https://shop.example/", "authorized": true, "match": true, "days": 60,
        "error": "", "fingerprint": "", "issuer": "Synthetic CA", "protocol": "TLSv1.3",
        "san": "shop.example", "subject": "shop.example", "trust": true, "valid": true,
        "valid_from": "2026-12-01T00:00:00Z", "valid_to": "2027-03-01T00:00:00Z"
    }))
    .unwrap();
    assert_eq!(certificate.url, "https://shop.example/");
    assert_eq!(certificate.certificate.days, Some(60));
}

#[test]
fn an_absent_index_answer_differs_from_a_cleared_one() {
    let json = |indexed| {
        serde_json::to_value(ProductYandexValuesInput {
            indexed,
            ..Default::default()
        })
        .unwrap()
    };
    assert_eq!(json(None).get("indexed"), None);
    assert_eq!(json(Some(None))["indexed"], serde_json::Value::Null);
    assert_eq!(json(Some(Some(ProductIndexed::Yes)))["indexed"], "yes");
}

#[tokio::test]
async fn blog_edit_and_calendar_view_match_the_wire() {
    let server = MockServer::start().await;
    let id: Uuid = ID.parse().unwrap();
    // The operation is the tag of the edit, beside its fields.
    Mock::given(method("PATCH"))
        .and(path(format!(
            "/api/projects/{ID}/implementation/blog/articles/{ID}"
        )))
        .and(body_json(
            json!({"op": "move_block", "block": ID, "direction": "down"}),
        ))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    // Unset view settings stay out of the address; the server chooses them.
    Mock::given(method("GET"))
        .and(path(format!("/api/projects/{ID}/calendar")))
        .and(|request: &wiremock::Request| {
            request.url.query()
                == Some("scope=tool&date=2026-12-24&tool=%D0%9F%D0%BE%D1%87%D1%82%D0%B0")
        })
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    let api = ApiClient::new(&server.uri()).unwrap();
    let edit = BlogEdit::MoveBlock {
        block: id,
        direction: BlogMoveDirection::Down,
    };
    let edited = api.edit_blog_article(id, id, &edit).await;
    assert_eq!(edited.unwrap_err().status(), Some(404));
    let scope = Some(CalendarScope::Tool);
    let read = api.get_calendar(id, scope, None, Some("2026-12-24"), None, Some("Почта"));
    assert_eq!(read.await.unwrap_err().status(), Some(404));
}

#[tokio::test]
async fn campaign_forecast_scope_and_defaults_match_the_wire() {
    let server = MockServer::start().await;
    let id: Uuid = ID.parse().unwrap();
    // The company's read without a picked campaign has no query at all.
    for query in [None, Some(format!("product_id={ID}&campaign_id={ID}"))] {
        Mock::given(method("GET"))
            .and(path(format!("/api/projects/{ID}/forecast/campaign-locks")))
            .and(move |request: &wiremock::Request| request.url.query() == query.as_deref())
            .respond_with(ResponseTemplate::new(404).set_body_json(json!({})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let api = ApiClient::new(&server.uri()).unwrap();
    for picked in [None, Some(id)] {
        let read = api.get_campaign_forecasts(id, picked, picked).await;
        assert_eq!(read.unwrap_err().status(), Some(404));
    }
    // The server fills in what a request leaves out.
    let journal: LearningJournalInput = serde_json::from_value(json!({"note": "ещё"})).unwrap();
    assert_eq!((journal.note.as_str(), journal.leads.as_str()), ("ещё", ""));
    let kind = json!({"kind": "foundation", "field": "segments"});
    assert_eq!(
        serde_json::from_value::<AladdinRecommendationKind>(kind).unwrap(),
        AladdinRecommendationKind::Foundation {
            field: AladdinFoundationField::Segments
        }
    );
}

#[tokio::test]
async fn evaluation_queries_and_numeric_version_match_the_wire() {
    let server = MockServer::start().await;
    let id: Uuid = ID.parse().unwrap();
    let query = format!(
        "campaign_id={ID}&placement=yandex_search&page_key=fixed%3Acatalog&period_start=2026-11-01&period_end=2026-11-14"
    );
    Mock::given(method("GET"))
        .and(path(format!(
            "/api/projects/{ID}/evaluation/direct-report/{ID}"
        )))
        .and(move |request: &wiremock::Request| request.url.query() == Some(query.as_str()))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api/projects/{ID}/evaluation/approved-comparisons"
        )))
        .and(|request: &wiremock::Request| {
            request.url.query() == Some("placement=yandex_rsya&company_only=true")
        })
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("/api/projects/{ID}/evaluation/business")))
        .and(header("If-Match", "3"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    let api = ApiClient::new(&server.uri()).unwrap();
    let search = EvaluationTool::YandexSearch;
    let day = |day| NaiveDate::from_ymd_opt(2026, 11, day).unwrap();
    let exact =
        api.get_exact_direct_report(id, id, id, None, search, "fixed:catalog", day(1), day(14));
    assert_eq!(exact.await.unwrap_err().status(), Some(404));
    let network = EvaluationTool::YandexRsya;
    let rows = api.get_approved_comparisons(id, network, None, Some(true), None, None);
    assert_eq!(rows.await.unwrap_err().status(), Some(404));
    let input: BusinessInput = serde_json::from_value(json!({
        "target": {"campaign_id": ID, "report_id": ID, "page_key": "fixed:catalog", "placement": "yandex_search"},
        "lead": {"source": "crm", "lead_id": "L1", "date": "2026-11-03", "qualification": "qualified", "orders": []}
    }))
    .unwrap();
    let saved = api.save_business(id, 3, None, &input).await;
    assert_eq!(saved.unwrap_err().status(), Some(404));
}

#[tokio::test]
async fn files_and_probes_keep_what_the_server_answers() {
    let server = MockServer::start().await;
    let id: Uuid = ID.parse().unwrap();
    let csv = "\u{feff}Раздел,Показатель".as_bytes();
    // The company's report has no query; a product's names the product.
    for query in [None, Some(format!("product={ID}"))] {
        Mock::given(method("GET"))
            .and(path(format!("/api/projects/{ID}/report/export.csv")))
            .and(move |request: &wiremock::Request| request.url.query() == query.as_deref())
            .respond_with(ResponseTemplate::new(200).set_body_raw(csv, "text/csv; charset=utf-8"))
            .expect(1)
            .mount(&server)
            .await;
    }
    for (route, status) in [("/healthz", 200), ("/readyz", 503)] {
        Mock::given(method("GET"))
            .and(path(route))
            .respond_with(ResponseTemplate::new(status).set_body_string("text"))
            .expect(1)
            .mount(&server)
            .await;
    }
    let api = ApiClient::new(&server.uri()).unwrap();
    for product in [None, Some(id)] {
        let file = api.export_report_csv(id, product).await.unwrap();
        assert_eq!(file.bytes, csv);
        assert_eq!(
            file.content_type.as_deref(),
            Some("text/csv; charset=utf-8")
        );
    }
    api.healthz().await.unwrap();
    assert_eq!(api.readyz().await.unwrap_err().status(), Some(503));
}

#[tokio::test]
async fn ad_link_scope_and_older_ads_match_the_wire() {
    let server = MockServer::start().await;
    let id: Uuid = ID.parse().unwrap();
    // The company's links have no query; a product's fresh read names both.
    for query in [None, Some(format!("product_id={ID}&from_direct=true"))] {
        Mock::given(method("GET"))
            .and(path(format!(
                "/api/projects/{ID}/implementation/direct-ad-links/rsya/{ID}"
            )))
            .and(move |request: &wiremock::Request| request.url.query() == query.as_deref())
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"ads": [], "candidates": [], "reason": "ad_missing"})),
            )
            .expect(1)
            .mount(&server)
            .await;
    }
    let api = ApiClient::new(&server.uri()).unwrap();
    let rsya = CompanyLaunchPlacement::Rsya;
    for (product, fresh) in [(None, None), (Some(id), Some(true))] {
        let links = api.get_links(id, rsya, id, product, fresh).await.unwrap();
        assert!(links.search_groups.is_empty());
        assert_eq!(links.reason, Some(DirectAdLinkReason::AdMissing));
    }
    // An ad saved before the button, callouts and quick links existed.
    let ad = json!({"id": "1", "headings": ["a"], "texts": [""], "images": []});
    let ad: RsyaAd = serde_json::from_value(ad).unwrap();
    assert_eq!((ad.cta, ad.callouts.len()), (RsyaCta::None, 0));
    let differs = json!({"status": "differs", "delta": "-12.50"});
    let compared: DirectBudgetComparison = serde_json::from_value(differs).unwrap();
    assert!(matches!(compared, DirectBudgetComparison::Differs { delta } if delta == "-12.50"));
}
