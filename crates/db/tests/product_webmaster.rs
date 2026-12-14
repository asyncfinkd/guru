use guru_db::{catalog, product_yandex, projects, users};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn product_webmaster_evidence_is_separate_from_manual_fields(pool: PgPool) {
    let user = users::create_with_personal_org(&pool, "webmaster@example.com", "Tester", "x")
        .await
        .unwrap();
    let org = users::default_organization(&pool, user.id)
        .await
        .unwrap()
        .unwrap();
    let project = projects::create(&pool, org, user.id, "Project")
        .await
        .unwrap();
    let product = catalog::create_product(
        &pool,
        user.id,
        project.id,
        catalog::ProductValues {
            name: "Product",
            continuum: None,
            description: None,
            primary_category_id: None,
            additional_category_ids: &[],
        },
    )
    .await
    .unwrap()
    .unwrap();
    let check = json!({"page": {"result": "passed"}});
    product_yandex::save_webmaster_check(&pool, project.id, product.id, &check)
        .await
        .unwrap();
    let task = json!({"task": {"status": "queued"}});
    product_yandex::save_webmaster_recrawl(&pool, project.id, product.id, &task)
        .await
        .unwrap();
    product_yandex::save_values(
        &pool,
        project.id,
        product.id,
        &product_yandex::Values {
            indexed: Some("no".into()),
            ..Default::default()
        },
        true,
    )
    .await
    .unwrap();
    product_yandex::save_webmaster_check(&pool, project.id, product.id, &check)
        .await
        .unwrap();
    let values = product_yandex::values(&pool, user.id, project.id, product.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(values.indexed.as_deref(), Some("no"));
    assert_eq!(values.webmaster_check.unwrap().0, check);
    assert_eq!(values.webmaster_recrawl.unwrap().0, task);
}
