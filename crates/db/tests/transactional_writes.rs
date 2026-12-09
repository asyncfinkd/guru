use guru_db::{catalog, product_search as search, projects, site_audit, users};
use serde_json::json;
use sqlx::{PgPool, types::Json};
use uuid::Uuid;

async fn fixture(pool: &PgPool) -> (Uuid, Uuid) {
    let owner = users::create_with_personal_org(pool, "atomic@example.com", "Owner", "x")
        .await
        .unwrap();
    let org = users::default_organization(pool, owner.id)
        .await
        .unwrap()
        .unwrap();
    let project = projects::create(pool, org, owner.id, "Atomic")
        .await
        .unwrap();
    (owner.id, project.id)
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn search_delete_keeps_unrelated_checks_and_rolls_back_if_pruning_fails(pool: PgPool) {
    let (owner, project) = fixture(&pool).await;
    let product = catalog::create_product(
        &pool,
        owner,
        project,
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
    .unwrap()
    .id;
    let fixed = search::GroupRow {
        id: guru_db::new_id(),
        jtbd_key: "test".into(),
        fixed: true,
        fixed_at: None,
        phrases: vec![],
        minus: String::new(),
        desired_leads: String::new(),
        desired_scenario: "base".into(),
        ads: Json(json!([])),
        callouts: Json(json!([])),
        sitelinks: Json(json!([])),
    };
    search::insert_group(&pool, project, product, &fixed)
        .await
        .unwrap();
    let key = format!("group:{}:1", fixed.id);
    assert!(
        search::set_check(&pool, project, product, &key, true)
            .await
            .unwrap()
    );
    assert!(matches!(
        search::delete_group(&pool, project, product, fixed.id)
            .await
            .unwrap(),
        search::DeleteGroup::Fixed
    ));
    let editing = search::GroupRow {
        fixed: false,
        ..fixed.clone()
    };
    assert!(
        search::save_group(&pool, project, product, &fixed, &editing)
            .await
            .unwrap()
    );

    sqlx::query(
        "alter table product_search_builds add constraint test_keep_group_check
                 check (cardinality(launch_checks) > 0)",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert!(
        search::delete_group(&pool, project, product, fixed.id)
            .await
            .is_err()
    );
    assert_eq!(
        search::groups(&pool, owner, project, product)
            .await
            .unwrap()
            .len(),
        1
    );
    sqlx::query("alter table product_search_builds drop constraint test_keep_group_check")
        .execute(&pool)
        .await
        .unwrap();

    let (a, b) = tokio::join!(
        search::delete_group(&pool, project, product, fixed.id),
        search::set_check(&pool, project, product, "campaign:2", true),
    );
    assert!(matches!(a.unwrap(), search::DeleteGroup::Deleted));
    assert!(b.unwrap());
    assert!(
        !search::set_check(&pool, project, product, &key, true)
            .await
            .unwrap()
    );
    assert_eq!(
        search::build(&pool, owner, project, product)
            .await
            .unwrap()
            .unwrap()
            .launch_checks,
        ["campaign:2"]
    );
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn agreement_decision_and_confirming_field_commit_together(pool: PgPool) {
    let (owner, project) = fixture(&pool).await;
    let card = "legal-user-agreement";
    sqlx::query(
        "alter table site_audit_pages add constraint test_reject_field
                 check (not (fields ? 'reject_me'))",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert!(
        site_audit::set_decision_with_field(
            &pool,
            owner,
            project,
            card,
            "implemented",
            ("reject_me", "x")
        )
        .await
        .is_err()
    );
    assert!(
        site_audit::decisions(&pool, owner, project)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        site_audit::set_decision_with_field(
            &pool,
            owner,
            project,
            card,
            "implemented",
            ("agreement_key", "v1")
        )
        .await
        .unwrap()
    );
    assert_eq!(
        site_audit::decisions(&pool, owner, project).await.unwrap()[0]
            .decision
            .as_deref(),
        Some("implemented")
    );
    assert_eq!(
        site_audit::pages(&pool, owner, project).await.unwrap()[0].fields["agreement_key"],
        "v1"
    );
}
