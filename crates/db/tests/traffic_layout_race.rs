use guru_db::{projects, traffic_layouts as db, traffic_services, users};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn traffic_layout_snapshot_protects_field_edits_and_replacement_is_atomic(pool: PgPool) {
    let owner = users::create_with_personal_org(&pool, "layout@example.com", "Owner", "x")
        .await
        .unwrap();
    let org = users::default_organization(&pool, owner.id)
        .await
        .unwrap()
        .unwrap();
    let project = projects::create(&pool, org, owner.id, "Traffic")
        .await
        .unwrap();
    let service = "company-telegram-ads";
    let old_layout = json!({"revision": "old"});
    let new_layout = json!({"revision": "new"});
    let empty = json!({});
    let keep = vec!["kept".to_owned()];
    let replacement = |layout, fields, restore| db::Replacement {
        layout,
        fields,
        keep: &keep,
        restore,
    };
    assert!(
        db::replace(
            &pool,
            project.id,
            service,
            None,
            replacement(&old_layout, &empty, None)
        )
        .await
        .unwrap()
    );
    let old = db::list(&pool, owner.id, project.id)
        .await
        .unwrap()
        .pop()
        .unwrap();

    let (a, b) = tokio::join!(
        db::set_field(
            &pool,
            project.id,
            service,
            &old.layout,
            "kept",
            "first",
            "a"
        ),
        db::set_field(
            &pool,
            project.id,
            service,
            &old.layout,
            "kept",
            "second",
            "b"
        ),
    );
    assert!(a.unwrap() && b.unwrap());
    assert!(
        !db::replace(
            &pool,
            project.id,
            service,
            Some(&old),
            replacement(&new_layout, &empty, None)
        )
        .await
        .unwrap()
    );
    let current = db::list(&pool, owner.id, project.id)
        .await
        .unwrap()
        .pop()
        .unwrap();
    assert_eq!(
        current.field_values.0,
        json!({"kept": {"first": "a", "second": "b"}})
    );

    traffic_services::set(&pool, project.id, service, "removed", Some(("done", "")))
        .await
        .unwrap();
    assert!(
        db::replace(
            &pool,
            project.id,
            service,
            Some(&current),
            replacement(
                &new_layout,
                &current.field_values.0,
                Some(("kept", "invalid"))
            ),
        )
        .await
        .is_err()
    );
    assert_eq!(
        db::list(&pool, owner.id, project.id).await.unwrap()[0]
            .layout
            .0,
        old_layout
    );
    assert_eq!(
        traffic_services::list(&pool, owner.id, project.id)
            .await
            .unwrap()[0]
            .step_id,
        "removed"
    );

    assert!(
        db::replace(
            &pool,
            project.id,
            service,
            Some(&current),
            replacement(&new_layout, &current.field_values.0, Some(("kept", "done"))),
        )
        .await
        .unwrap()
    );
    assert!(
        !db::set_field(
            &pool,
            project.id,
            service,
            &old.layout,
            "kept",
            "first",
            "stale"
        )
        .await
        .unwrap()
    );
    let marks = traffic_services::list(&pool, owner.id, project.id)
        .await
        .unwrap();
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].step_id, "kept");
}
