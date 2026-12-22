#![cfg(not(target_arch = "wasm32"))]

mod support {
    pub mod journey;
}
/// Start a disposable PostgreSQL/API with registration enabled before running.
#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn initial_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::journey::exercise(&origin, format!("f02-native-{now}@example.test"))
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable API with signup disabled (GURU_CONTRACT_API_DISABLED_ORIGIN)"]
async fn real_api_forbidden_signup() {
    use guru_api_client::{ApiClient, contracts::RegisterRequest};
    let origin =
        std::env::var("GURU_CONTRACT_API_DISABLED_ORIGIN").expect("local disabled API origin");
    let client = ApiClient::new(&origin).unwrap();
    assert!(matches!(
        client.origin().host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    let err = client
        .register(&RegisterRequest {
            email: "f02-disabled@example.test".into(),
            name: "Fixture".into(),
            password: "synthetic-disabled-signup".into(),
        })
        .await
        .unwrap_err();
    assert_eq!(err.status(), Some(403));
    assert_eq!(err.code(), Some("signup_disabled"));
}
