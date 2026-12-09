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

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn vk_launch_cannot_write_after_readiness_inputs_change(pool: PgPool) {
    use product_vk::{CheckedEdit, Snapshot, WorkspaceMap};
    use serde_json::json;

    let owner = users::create_with_personal_org(&pool, "vk-launch@example.com", "Owner", "x")
        .await
        .unwrap();
    let org = users::default_organization(&pool, owner.id)
        .await
        .unwrap()
        .unwrap();
    let project = projects::create(&pool, org, owner.id, "Launch")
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
    let snapshot = Snapshot::default();
    let checked = |expected| {
        product_vk::apply_checked(
            &pool,
            owner.id,
            project.id,
            product.id,
            expected,
            CheckedEdit::Field("launch_status", Some(json!("ready"))),
        )
    };
    let outsider = users::create_with_personal_org(&pool, "vk-outside@example.com", "Other", "x")
        .await
        .unwrap();
    assert!(
        !product_vk::apply_checked(
            &pool,
            outsider.id,
            project.id,
            product.id,
            &snapshot,
            CheckedEdit::Field("launch_status", Some(json!("ready"))),
        )
        .await
        .unwrap()
    );

    product_vk::save_workspace_value(
        &pool,
        project.id,
        product.id,
        WorkspaceMap::StageOverrides,
        "creative",
        Some(json!("problem")),
    )
    .await
    .unwrap();
    assert!(!checked(&snapshot).await.unwrap());

    let creative = product_vk::VkCreativeRow {
        id: guru_db::new_id(),
        status: "not_started".into(),
        ..Default::default()
    };
    assert!(
        product_vk::insert_creative(&pool, project.id, product.id, &creative, 100)
            .await
            .unwrap()
    );
    let latest = Snapshot {
        workspace: product_vk::workspace(&pool, owner.id, project.id, product.id)
            .await
            .unwrap()
            .unwrap(),
        creatives: vec![creative.clone()],
        ..Snapshot::default()
    };
    assert!(
        product_vk::apply_checked(
            &pool,
            owner.id,
            project.id,
            product.id,
            &latest,
            CheckedEdit::Creative {
                id: creative.id,
                column: "headline",
                value: "Updated"
            },
        )
        .await
        .unwrap()
    );
    assert!(!checked(&latest).await.unwrap());
    let latest = Snapshot {
        creatives: product_vk::creatives(&pool, owner.id, project.id, product.id)
            .await
            .unwrap(),
        workspace: latest.workspace.clone(),
        target: latest.target.clone(),
    };
    assert!(checked(&latest).await.unwrap());
}
