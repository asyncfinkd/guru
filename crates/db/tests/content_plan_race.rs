use guru_db::{content_plan, projects, users};
use sqlx::PgPool;

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn concurrent_planning_creates_one_company_activity(pool: PgPool) {
    let owner = users::create_with_personal_org(&pool, "plan-owner@example.com", "Owner", "x")
        .await
        .unwrap();
    let org = users::default_organization(&pool, owner.id)
        .await
        .unwrap()
        .unwrap();
    let project = projects::create(&pool, org, owner.id, "Plan")
        .await
        .unwrap();
    let add = || {
        content_plan::add_activity(
            &pool,
            project.id,
            None,
            guru_db::new_id(),
            "pr",
            "topic",
            "Объявление",
        )
    };
    let (a, b) = tokio::join!(add(), add());
    assert_ne!(a.unwrap(), b.unwrap());
    assert_eq!(
        content_plan::activities(&pool, owner.id, project.id, None)
            .await
            .unwrap()
            .len(),
        1
    );
}
