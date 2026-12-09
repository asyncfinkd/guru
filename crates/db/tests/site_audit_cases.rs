use guru_db::{projects, site_audit, users};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn site_audit_cases_cannot_overwrite_a_newer_snapshot(pool: PgPool) {
    let owner = users::create_with_personal_org(&pool, "case-owner@example.com", "Owner", "x")
        .await
        .unwrap();
    let org = users::default_organization(&pool, owner.id)
        .await
        .unwrap()
        .unwrap();
    let project = projects::create(&pool, org, owner.id, "Cases")
        .await
        .unwrap();
    let stranger =
        users::create_with_personal_org(&pool, "case-stranger@example.com", "Other", "x")
            .await
            .unwrap();
    let start = json!([]);
    let first = json!([{ "title": "Первый" }]);
    let second = json!([{ "title": "Второй" }]);
    let merged = json!([{ "title": "Первый" }, { "title": "Второй" }]);
    assert!(
        !site_audit::set_cases(&pool, stranger.id, project.id, "home", &start, &second)
            .await
            .unwrap()
    );
    assert!(
        site_audit::set_cases(&pool, owner.id, project.id, "home", &start, &first)
            .await
            .unwrap()
    );
    assert!(
        !site_audit::set_cases(&pool, owner.id, project.id, "home", &start, &second)
            .await
            .unwrap()
    );
    assert!(
        site_audit::set_cases(&pool, owner.id, project.id, "home", &first, &merged)
            .await
            .unwrap()
    );
    let pages = site_audit::pages(&pool, owner.id, project.id)
        .await
        .unwrap();
    assert_eq!(pages[0].cases, merged);
}
