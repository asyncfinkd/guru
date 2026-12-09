use guru_db::{catalog, product_vk, projects, users};
use sqlx::PgPool;

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn concurrent_vk_creative_additions_respect_limit(pool: PgPool) {
    let owner = users::create_with_personal_org(&pool, "vk@example.com", "Owner", "x")
        .await
        .unwrap();
    let org = users::default_organization(&pool, owner.id)
        .await
        .unwrap()
        .unwrap();
    let project = projects::create(&pool, org, owner.id, "VK").await.unwrap();
    let product = catalog::create_product(
        &pool,
        owner.id,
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
    let first = product_vk::VkCreativeRow {
        id: guru_db::new_id(),
        status: "not_started".into(),
        ..Default::default()
    };
    let second = product_vk::VkCreativeRow {
        id: guru_db::new_id(),
        ..first.clone()
    };
    let (a, b) = tokio::join!(
        product_vk::insert_creative(&pool, project.id, product.id, &first, 1),
        product_vk::insert_creative(&pool, project.id, product.id, &second, 1),
    );
    assert_ne!(a.unwrap(), b.unwrap());
    assert_eq!(
        product_vk::creatives(&pool, owner.id, project.id, product.id)
            .await
            .unwrap()
            .len(),
        1
    );
}
