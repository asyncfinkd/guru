#![cfg(not(target_arch = "wasm32"))]

//! Deterministic transport regressions for error responses and cookie handling.
use guru_api_client::{ApiClient, ApiError, contracts::*};
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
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
