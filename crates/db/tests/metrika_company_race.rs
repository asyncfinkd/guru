use guru_db::{metrika_company as db, projects, users};
use sqlx::PgPool;

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn metrika_writes_preserve_unrelated_values_and_reject_stale_checks(pool: PgPool) {
    let user = users::create_with_personal_org(&pool, "metrika@example.com", "Owner", "x")
        .await
        .unwrap();
    let org = users::default_organization(&pool, user.id)
        .await
        .unwrap()
        .unwrap();
    let project = projects::create(&pool, org, user.id, "Metrika")
        .await
        .unwrap();
    let old = db::Values {
        counter_id: Some("12".into()),
        ..Default::default()
    };
    db::save_settings(&pool, project.id, &old).await.unwrap();
    assert!(
        db::save_counter_check(&pool, project.id, Some("12"), "found")
            .await
            .unwrap()
    );
    db::save_settings(&pool, project.id, &old).await.unwrap();
    assert_eq!(
        db::get(&pool, user.id, project.id)
            .await
            .unwrap()
            .unwrap()
            .counter_check
            .as_deref(),
        Some("found")
    );
    let new = db::Values {
        counter_id: Some("34".into()),
        ..Default::default()
    };
    db::save_settings(&pool, project.id, &new).await.unwrap();
    assert!(
        !db::save_counter_check(&pool, project.id, Some("12"), "found")
            .await
            .unwrap()
    );
    let goal = db::Values {
        primary_goal_id: Some("56".into()),
        primary_goal_counter: Some("34".into()),
        ..old
    };
    db::save_primary_goal(&pool, project.id, &goal)
        .await
        .unwrap();
    db::save_settings(&pool, project.id, &new).await.unwrap();
    let saved = db::get(&pool, user.id, project.id).await.unwrap().unwrap();
    assert_eq!(saved.counter_id.as_deref(), Some("34"));
    assert_eq!(saved.primary_goal_id.as_deref(), Some("56"));
    assert!(saved.counter_check.is_none());
}
