//! The Postgres queue (TECH.md «Background jobs»): enqueue with dedupe, claim with `skip locked`, leases, retries
//! with backoff, «again», cleanup and the worker loop. One fresh database per test (`sqlx::test`).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use guru_jobs::{
    BoxFuture, Handler, Job, JobError, NewJob, Outcome, Worker, WorkerConfig, again, claim,
    delete_finished, enqueue, fail, finish, get,
};
use serde_json::json;
use sqlx::PgPool;

const LEASE: Duration = Duration::from_secs(60);

fn kinds(k: &[&str]) -> Vec<String> {
    k.iter().map(|s| (*s).to_owned()).collect()
}

async fn make_due(pool: &PgPool) {
    sqlx::query("update jobs set run_at = now() - interval '1 second' where status = 'queued'")
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn enqueue_dedupes_unfinished_jobs(pool: PgPool) {
    let mut new = NewJob::new("demo", json!({"n": 1}));
    new.dedupe_key = Some("demo:1".into());
    let first = enqueue(&pool, &new).await.unwrap();
    assert!(first.created);
    assert_eq!(first.job.status, "queued");
    assert_eq!(first.job.payload.0, json!({"n": 1}));
    let second = enqueue(&pool, &new).await.unwrap();
    assert!(!second.created, "an unfinished job holds the key");
    assert_eq!(second.job.id, first.job.id);

    // Once finished, the key is free again.
    let job = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert!(finish(&pool, &job, &json!({"ok": true})).await.unwrap());
    let third = enqueue(&pool, &new).await.unwrap();
    assert!(third.created);
    assert_ne!(third.job.id, first.job.id);
    let done = get(&pool, first.job.id).await.unwrap().unwrap();
    assert_eq!(done.status, "done");
    assert_eq!(done.result.unwrap().0, json!({"ok": true}));
    assert!(done.finished_at.is_some());
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn claim_takes_due_jobs_of_known_kinds_in_order(pool: PgPool) {
    let mut later = NewJob::new("demo", json!({}));
    later.run_at = Some(chrono::Utc::now() + chrono::Duration::hours(1));
    enqueue(&pool, &later).await.unwrap();
    let other = enqueue(&pool, &NewJob::new("other", json!({})))
        .await
        .unwrap();
    let a = enqueue(&pool, &NewJob::new("demo", json!({"n": "a"})))
        .await
        .unwrap();
    let b = enqueue(&pool, &NewJob::new("demo", json!({"n": "b"})))
        .await
        .unwrap();

    let first = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(first.id, a.job.id, "oldest due first");
    assert_eq!(
        (first.status.as_str(), first.attempts),
        ("running", 1),
        "claimed and counted"
    );
    assert!(first.locked_until.unwrap() > chrono::Utc::now());
    let second = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(second.id, b.job.id);
    assert!(
        claim(&pool, &kinds(&["demo"]), LEASE)
            .await
            .unwrap()
            .is_none(),
        "the future job and the other kind are not taken"
    );
    let o = claim(&pool, &kinds(&["other"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(o.id, other.job.id);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn claim_skips_rows_locked_by_another_transaction(pool: PgPool) {
    let a = enqueue(&pool, &NewJob::new("demo", json!({"n": "a"})))
        .await
        .unwrap();
    let b = enqueue(&pool, &NewJob::new("demo", json!({"n": "b"})))
        .await
        .unwrap();
    // Another worker is in the middle of claiming `a`: its row is locked.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("select id from jobs where id = $1 for update")
        .bind(a.job.id)
        .execute(&mut *tx)
        .await
        .unwrap();
    let got = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        got.id, b.job.id,
        "the locked row is skipped, not waited for"
    );
    assert!(
        claim(&pool, &kinds(&["demo"]), LEASE)
            .await
            .unwrap()
            .is_none()
    );
    tx.rollback().await.unwrap();
    let got = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(got.id, a.job.id);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn concurrent_claims_never_share_a_job(pool: PgPool) {
    for n in 0..20 {
        enqueue(&pool, &NewJob::new("demo", json!({ "n": n })))
            .await
            .unwrap();
    }
    let tasks: Vec<_> = (0..8)
        .map(|_| {
            let pool = pool.clone();
            tokio::spawn(async move {
                let mut mine = Vec::new();
                while let Some(j) = claim(&pool, &kinds(&["demo"]), LEASE).await.unwrap() {
                    mine.push(j.id);
                }
                mine
            })
        })
        .collect();
    let mut all = Vec::new();
    for t in tasks {
        all.extend(t.await.unwrap());
    }
    let n = all.len();
    all.sort();
    all.dedup();
    assert_eq!((n, all.len()), (20, 20));
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn expired_lease_is_claimed_again_and_the_old_claim_is_void(pool: PgPool) {
    enqueue(&pool, &NewJob::new("demo", json!({})))
        .await
        .unwrap();
    let crashed = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert!(
        claim(&pool, &kinds(&["demo"]), LEASE)
            .await
            .unwrap()
            .is_none(),
        "leased"
    );
    sqlx::query("update jobs set locked_until = now() - interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();
    let again_claimed = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(again_claimed.id, crashed.id);
    assert_eq!(again_claimed.attempts, 2);
    assert!(
        !finish(&pool, &crashed, &json!({})).await.unwrap(),
        "the lost claim cannot finish the job"
    );
    assert!(finish(&pool, &again_claimed, &json!({})).await.unwrap());
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn expired_last_attempt_fails_and_releases_the_dedupe_key(pool: PgPool) {
    let mut new = NewJob::new("demo", json!({}));
    new.max_attempts = 2;
    new.dedupe_key = Some("demo:expired".into());
    let id = enqueue(&pool, &new).await.unwrap().job.id;
    let kinds = kinds(&["demo"]);

    for attempt in 1..=2 {
        let job = claim(&pool, &kinds, LEASE).await.unwrap().unwrap();
        assert_eq!((job.id, job.attempts), (id, attempt));
        assert!(claim(&pool, &kinds, LEASE).await.unwrap().is_none());
        sqlx::query("update jobs set locked_until = now() - interval '1 second' where id = $1")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }

    assert!(claim(&pool, &kinds, LEASE).await.unwrap().is_none());
    let failed = get(&pool, id).await.unwrap().unwrap();
    assert_eq!((failed.status.as_str(), failed.attempts), ("failed", 2));
    assert_eq!(failed.last_error.as_deref(), Some("timeout"));
    assert!(failed.finished_at.is_some());
    assert!(failed.locked_until.is_none());
    assert!(failed.note.is_none());
    assert!(!finish(&pool, &failed, &json!({})).await.unwrap());
    let replacement = enqueue(&pool, &new).await.unwrap();
    assert!(replacement.created);
    assert_ne!(replacement.job.id, id);
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn exhausted_locked_job_does_not_block_a_due_job(pool: PgPool) {
    let mut new = NewJob::new("demo", json!({}));
    new.max_attempts = 1;
    let id = enqueue(&pool, &new).await.unwrap().job.id;
    let kinds = kinds(&["demo"]);
    let old = claim(&pool, &kinds, LEASE).await.unwrap().unwrap();
    sqlx::query("update jobs set locked_until = now() - interval '1 second' where id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let due = enqueue(&pool, &new).await.unwrap().job.id;

    let mut tx = pool.begin().await.unwrap();
    sqlx::query("select id from jobs where id = $1 for update")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    let claim_result = tokio::time::timeout(Duration::from_secs(5), claim(&pool, &kinds, LEASE))
        .await
        .expect("a locked expired job must not stall other work");
    assert_eq!(claim_result.unwrap().unwrap().id, due);
    assert_eq!(get(&pool, id).await.unwrap().unwrap().status, "running");
    tx.rollback().await.unwrap();
    assert!(claim(&pool, &kinds, LEASE).await.unwrap().is_none());
    assert_eq!(get(&pool, id).await.unwrap().unwrap().status, "failed");
    assert!(!finish(&pool, &old, &json!({})).await.unwrap());
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn failures_retry_with_delay_until_attempts_run_out(pool: PgPool) {
    let mut new = NewJob::new("demo", json!({}));
    new.max_attempts = 2;
    enqueue(&pool, &new).await.unwrap();
    let job = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert!(
        fail(
            &pool,
            &job,
            "api_unavailable",
            Some(Duration::from_secs(30))
        )
        .await
        .unwrap()
    );
    let row = get(&pool, job.id).await.unwrap().unwrap();
    assert_eq!(row.status, "queued");
    assert_eq!(row.last_error.as_deref(), Some("api_unavailable"));
    assert!(row.run_at > chrono::Utc::now() + chrono::Duration::seconds(20));
    assert!(
        claim(&pool, &kinds(&["demo"]), LEASE)
            .await
            .unwrap()
            .is_none(),
        "not before the delay"
    );
    make_due(&pool).await;
    let job = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(job.attempts, 2);
    fail(
        &pool,
        &job,
        "api_unavailable",
        Some(Duration::from_secs(30)),
    )
    .await
    .unwrap();
    let row = get(&pool, job.id).await.unwrap().unwrap();
    assert_eq!(row.status, "failed", "the last attempt fails for good");
    assert!(row.finished_at.is_some());
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn again_requeues_without_counting_a_failure(pool: PgPool) {
    enqueue(&pool, &NewJob::new("demo", json!({})))
        .await
        .unwrap();
    let job = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    assert!(
        again(
            &pool,
            &job,
            Duration::from_secs(120),
            Some("report_pending")
        )
        .await
        .unwrap()
    );
    let row = get(&pool, job.id).await.unwrap().unwrap();
    assert_eq!(
        (row.status.as_str(), row.attempts, row.note.as_deref()),
        ("queued", 0, Some("report_pending"))
    );
    assert!(row.run_at > chrono::Utc::now() + chrono::Duration::seconds(100));
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn delete_finished_keeps_recent_and_unfinished_jobs(pool: PgPool) {
    for _ in 0..3 {
        enqueue(&pool, &NewJob::new("demo", json!({})))
            .await
            .unwrap();
    }
    let a = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    finish(&pool, &a, &json!({})).await.unwrap();
    let b = claim(&pool, &kinds(&["demo"]), LEASE)
        .await
        .unwrap()
        .unwrap();
    fail(&pool, &b, "x", None).await.unwrap();
    sqlx::query("update jobs set finished_at = now() - interval '40 days' where id = $1")
        .bind(a.id)
        .execute(&pool)
        .await
        .unwrap();
    let n = delete_finished(&pool, Duration::from_secs(30 * 86400))
        .await
        .unwrap();
    assert_eq!(n, 1);
    let left: i64 = sqlx::query_scalar("select count(*) from jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 2);
}

/// A handler that fails once, then asks to run again, then finishes.
struct Flaky(AtomicUsize);

impl Handler for Flaky {
    fn kind(&self) -> &'static str {
        "flaky"
    }
    fn run<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, Result<Outcome, JobError>> {
        Box::pin(async move {
            match self.0.fetch_add(1, Ordering::SeqCst) {
                0 => Err(JobError::retry("api_unavailable")),
                1 => Ok(Outcome::Again {
                    after: Duration::from_secs(60),
                    note: Some("report_pending".into()),
                }),
                2 => panic!("handler bug"),
                _ => Ok(Outcome::Done(json!({"payload": job.payload.0}))),
            }
        })
    }
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn worker_runs_handlers_to_their_outcome(pool: PgPool) {
    let worker = Worker::new(
        pool.clone(),
        WorkerConfig::default(),
        vec![Arc::new(Flaky(AtomicUsize::new(0)))],
    );
    let id = enqueue(&pool, &NewJob::new("flaky", json!({"x": 1})))
        .await
        .unwrap()
        .job
        .id;
    enqueue(&pool, &NewJob::new("unknown", json!({})))
        .await
        .unwrap();
    assert_eq!(worker.run_due().await.unwrap(), 1, "only known kinds");
    let row = get(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        (row.status.as_str(), row.last_error.as_deref()),
        ("queued", Some("api_unavailable"))
    );
    make_due(&pool).await;
    worker.run_due().await.unwrap();
    let row = get(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        (row.status.as_str(), row.note.as_deref(), row.attempts),
        ("queued", Some("report_pending"), 0)
    );
    make_due(&pool).await;
    worker.run_due().await.unwrap();
    let row = get(&pool, id).await.unwrap().unwrap();
    assert_eq!(
        (row.status.as_str(), row.last_error.as_deref()),
        ("queued", Some("panic")),
        "a panic is a failed attempt"
    );
    make_due(&pool).await;
    worker.run_due().await.unwrap();
    let row = get(&pool, id).await.unwrap().unwrap();
    assert_eq!(row.status, "done");
    assert_eq!(row.result.unwrap().0, json!({"payload": {"x": 1}}));
}

#[sqlx::test(migrator = "guru_db::MIGRATOR")]
async fn worker_loop_stops_on_shutdown(pool: PgPool) {
    let worker = Worker::new(
        pool.clone(),
        WorkerConfig {
            poll: Duration::from_millis(20),
            ..WorkerConfig::default()
        },
        vec![Arc::new(Flaky(AtomicUsize::new(3)))],
    );
    let (tx, rx) = tokio::sync::watch::channel(false);
    let handle = tokio::spawn(worker.run(rx));
    let id = enqueue(&pool, &NewJob::new("flaky", json!({})))
        .await
        .unwrap()
        .job
        .id;
    let mut done = false;
    for _ in 0..200 {
        if get(&pool, id).await.unwrap().unwrap().status == "done" {
            done = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(done, "the loop picks up a new job");
    tx.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(5), handle)
        .await
        .expect("stops")
        .unwrap();
}
