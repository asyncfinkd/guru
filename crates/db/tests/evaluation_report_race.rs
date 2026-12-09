//! `evaluation::insert_report` under concurrency: two imports planned from the same ledger must not both commit
//! (docs: Gate 4 imports are counted once).

use chrono::NaiveDate;
use guru_db::evaluation::{self, NewCampaign, NewReport, NewSnapshot, ReportWrite};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn project(pool: &PgPool) -> (Uuid, Uuid) {
    let user = guru_db::users::create_with_personal_org(pool, "race@example.com", "Race", "x")
        .await
        .unwrap();
    let org = guru_db::users::default_organization(pool, user.id)
        .await
        .unwrap()
        .unwrap();
    let project = guru_db::projects::create(pool, org, user.id, "Race")
        .await
        .unwrap();
    (user.id, project.id)
}

fn report(planned_from: Vec<Uuid>, superseded: Vec<Uuid>) -> NewReport {
    let day = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
    NewReport {
        product_id: None,
        source: "file".into(),
        tool: "yandex_direct".into(),
        family: "direct".into(),
        account_id: "acc".into(),
        report_type: "perf".into(),
        search_kind: None,
        file_name: "report.xlsx".into(),
        status: if superseded.is_empty() {
            "imported"
        } else {
            "updated"
        }
        .into(),
        import_key: "key".into(),
        import_axis: "axis".into(),
        entity_ids: vec!["1".into()],
        digest: "d".into(),
        direct_digest: "dd".into(),
        meta: json!({}),
        direct: None,
        source_columns: Vec::new(),
        counts: json!({}),
        superseded,
        planned_from,
        campaigns: vec![NewCampaign {
            tool: "yandex_direct".into(),
            family: "direct".into(),
            account_id: "acc".into(),
            external_id: "1".into(),
            name: "Campaign".into(),
            campaign_type: "text".into(),
            product_id: None,
        }],
        records: Vec::new(),
        snapshots: vec![NewSnapshot {
            external_id: "1".into(),
            period_start: day,
            period_end: day,
            report_type: "perf".into(),
            metrics: json!({ "spend": "100" }),
        }],
        links: Vec::new(),
    }
}

async fn active(pool: &PgPool, project: Uuid) -> i64 {
    sqlx::query_scalar(
        "select count(*) from evaluation_imports
          where project_id = $1 and kind = 'report' and status in ('imported', 'updated')",
    )
    .bind(project)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn parallel_imports_of_one_ledger_commit_once(pool: PgPool) {
    let (user, project) = project(&pool).await;
    let a = report(Vec::new(), Vec::new());
    let b = report(Vec::new(), Vec::new());
    let (ra, rb) = tokio::join!(
        evaluation::insert_report(&pool, project, user, &a),
        evaluation::insert_report(&pool, project, user, &b),
    );
    let results = [ra.unwrap(), rb.unwrap()];
    let inserted = results
        .iter()
        .filter(|r| matches!(r, ReportWrite::Inserted(_)))
        .count();
    assert_eq!(inserted, 1, "{results:?}");
    assert!(results.contains(&ReportWrite::Stale));
    assert_eq!(active(&pool, project).await, 1);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn an_import_planned_before_another_commit_is_stale(pool: PgPool) {
    let (user, project) = project(&pool).await;
    let ReportWrite::Inserted(first) =
        evaluation::insert_report(&pool, project, user, &report(Vec::new(), Vec::new()))
            .await
            .unwrap()
    else {
        panic!("first import refused");
    };
    // Planned from the empty ledger: refused, nothing written.
    let stale = evaluation::insert_report(&pool, project, user, &report(Vec::new(), Vec::new()))
        .await
        .unwrap();
    assert_eq!(stale, ReportWrite::Stale);
    // Planned from the current ledger: replaces the first import.
    let update = evaluation::insert_report(&pool, project, user, &report(vec![first], vec![first]))
        .await
        .unwrap();
    assert!(matches!(update, ReportWrite::Inserted(_)));
    assert_eq!(active(&pool, project).await, 1);
}
