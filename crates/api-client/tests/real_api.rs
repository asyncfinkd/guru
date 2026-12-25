#![cfg(not(target_arch = "wasm32"))]

mod support {
    pub mod economics_support;
    pub mod g00_company;
    pub mod g00_passport;
    pub mod g00_product;
    pub mod g01_comparison;
    pub mod g01_demand;
    pub mod g01_site_audit;
    pub mod g01_site_pages;
    pub mod g02_traffic;
    pub mod g03_ads;
    pub mod g03_content;
    pub mod g04_evaluation;
    pub mod g05_forecast;
    pub mod g06_reports;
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

#[tokio::test]
#[ignore = "requires a seeded local disposable GURU API (GURU_ECONOMICS_FIXTURE_OUTPUT)"]
async fn economics_support_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let fixture_path = std::env::var("GURU_ECONOMICS_FIXTURE_OUTPUT").expect("seed fixture path");
    let fixture = serde_json::from_slice(&std::fs::read(fixture_path).unwrap()).unwrap();
    support::economics_support::exercise(&origin, fixture, true)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g00_company_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g00_company::exercise(&origin, format!("f02-g00-native-{now}@example.test"))
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g00_product_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g00_product::exercise(&origin, format!("f02-product-native-{now}@example.test"))
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g01_demand_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g01_demand::exercise(&origin, format!("f02-demand-native-{now}@example.test"))
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g01_comparison_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g01_comparison::exercise(&origin, format!("f02-comparison-native-{now}@example.test"))
        .await
        .unwrap();
}

/// Start a disposable PostgreSQL/API with registration enabled before running.
#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g01_site_audit_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g01_site_audit::exercise(&origin, format!("f02-site-audit-native-{now}@example.test"))
        .await
        .unwrap();
}

/// Start a disposable PostgreSQL/API with registration enabled before running.
#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g01_site_pages_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g01_site_pages::exercise(&origin, format!("f02-site-pages-native-{now}@example.test"))
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g00_passport_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g00_passport::exercise(&origin, format!("f02-passport-native-{now}@example.test"))
        .await
        .unwrap();
}

/// Uses a seed once: it binds and disconnects the synthetic Yandex grants.
#[tokio::test]
#[ignore = "requires a seeded local disposable GURU API and Yandex stub (GURU_PASSPORT_FIXTURE_OUTPUT)"]
async fn g00_passport_sources_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let fixture_path = std::env::var("GURU_PASSPORT_FIXTURE_OUTPUT").expect("seed fixture path");
    let fixture = serde_json::from_slice(&std::fs::read(fixture_path).unwrap()).unwrap();
    support::g00_passport::exercise_sources(&origin, fixture)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g02_traffic_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g02_traffic::exercise(&origin, format!("f02-traffic-native-{now}@example.test"))
        .await
        .unwrap();
}

/// Uses a seed once: it saves goals, items and checks of the connected project.
#[tokio::test]
#[ignore = "requires a seeded local disposable GURU API and Yandex stub (GURU_TRAFFIC_FIXTURE_OUTPUT)"]
async fn g02_traffic_sources_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let fixture_path = std::env::var("GURU_TRAFFIC_FIXTURE_OUTPUT").expect("seed fixture path");
    let fixture = serde_json::from_slice(&std::fs::read(fixture_path).unwrap()).unwrap();
    support::g02_traffic::exercise_sources(&origin, fixture)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g03_content_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g03_content::exercise(&origin, format!("f02-content-native-{now}@example.test"))
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g03_ads_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g03_ads::exercise(&origin, format!("f02-ads-native-{now}@example.test"))
        .await
        .unwrap();
}

/// Uses a seed once: it approves plans and links ads of the connected project.
#[tokio::test]
#[ignore = "requires a seeded local disposable GURU API and Yandex stub (GURU_ADS_FIXTURE_OUTPUT)"]
async fn g03_ads_sources_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let fixture_path = std::env::var("GURU_ADS_FIXTURE_OUTPUT").expect("seed fixture path");
    let fixture = serde_json::from_slice(&std::fs::read(fixture_path).unwrap()).unwrap();
    support::g03_ads::exercise_sources(&origin, fixture)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g05_forecast_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g05_forecast::exercise(&origin, format!("f02-forecast-native-{now}@example.test"))
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g06_reports_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g06_reports::exercise(&origin, format!("f02-reports-native-{now}@example.test"))
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires a local disposable GURU API (GURU_CONTRACT_API_ORIGIN)"]
async fn g04_evaluation_operations_through_real_api() {
    let origin = std::env::var("GURU_CONTRACT_API_ORIGIN").expect("local API origin");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    support::g04_evaluation::exercise(&origin, format!("f02-evaluation-native-{now}@example.test"))
        .await
        .unwrap();
}
