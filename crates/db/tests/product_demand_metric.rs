use guru_db::{catalog, product_demand as demand, projects, users};
use sqlx::PgPool;

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn automatic_metric_fill_cannot_overwrite_a_concurrent_user_edit(pool: PgPool) {
    let owner = users::create_with_personal_org(&pool, "demand@example.com", "Owner", "x")
        .await
        .unwrap();
    let org = users::default_organization(&pool, owner.id)
        .await
        .unwrap()
        .unwrap();
    let project = projects::create(&pool, org, owner.id, "Demand")
        .await
        .unwrap();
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
    assert!(
        demand::ensure(
            &pool,
            project.id,
            product.id,
            "coffee",
            "coffee",
            &Default::default()
        )
        .await
        .unwrap()
    );
    assert!(
        demand::set_metric(&pool, project.id, product.id, "coffee", "vol", "17")
            .await
            .unwrap()
    );
    assert!(
        !demand::set_metric_if_unchanged(
            &pool,
            project.id,
            product.id,
            "coffee",
            "vol",
            "8",
            Some("")
        )
        .await
        .unwrap()
    );
    assert!(
        demand::set_metric_if_unchanged(
            &pool,
            project.id,
            product.id,
            "coffee",
            "query_count",
            "9",
            Some("")
        )
        .await
        .unwrap()
    );
    let rows = demand::list(&pool, owner.id, project.id, product.id)
        .await
        .unwrap();
    assert_eq!(
        (rows[0].vol.as_str(), rows[0].query_count.as_str()),
        ("17", "9")
    );
}
