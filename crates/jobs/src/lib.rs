//! Background jobs (TECH.md «Background jobs»): a small runner on a Postgres queue, no extra infrastructure.
//!
//! - **Queue** (`jobs` table, migration `20270146000000_jobs.sql`): [`enqueue`] adds a job (at most one unfinished
//!   job per `dedupe_key`); [`claim`] takes the oldest due one with `for update skip locked`, so several workers
//!   never take the same job, and leases it (`locked_until`); a running job whose lease passed (a crashed worker) is
//!   due again when it has attempts remaining. An expired final attempt fails with `timeout`.
//! - **Outcome** of a run: [`Outcome::Done`] finishes it; [`Outcome::Again`] queues it again later on purpose (a
//!   Direct report Yandex is still building, the next hourly cleanup) without counting a failure;
//!   [`JobError::Retry`] queues it again after [`backoff`] until `max_attempts`; [`JobError::Fatal`] fails it at once.
//! - **Worker** ([`Worker::run`]): `concurrency` loops that claim and run due jobs of the registered kinds, polling
//!   every `poll`; on shutdown they finish the job in hand and stop.
//!
//! Errors and notes are stable codes: never a token, a provider body or personal data.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use sqlx::types::Json;
use tokio::sync::watch;
use uuid::Uuid;

/// A job row.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Job {
    pub id: Uuid,
    pub kind: String,
    pub payload: Json<Value>,
    pub project_id: Option<Uuid>,
    pub requested_by: Option<Uuid>,
    pub dedupe_key: Option<String>,
    /// `queued`, `running`, `done` or `failed`.
    pub status: String,
    pub run_at: DateTime<Utc>,
    /// Claims of the current run (1 while the first run is in hand).
    pub attempts: i32,
    pub max_attempts: i32,
    pub locked_until: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub note: Option<String>,
    pub result: Option<Json<Value>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

const COLUMNS: &str =
    "id, kind, payload, project_id, requested_by, dedupe_key, status, run_at, attempts,
    max_attempts, locked_until, last_error, note, result, created_at, updated_at, finished_at";

/// A job to add.
#[derive(Debug, Clone)]
pub struct NewJob {
    pub kind: String,
    pub payload: Value,
    pub project_id: Option<Uuid>,
    pub requested_by: Option<Uuid>,
    /// At most one unfinished (queued or running) job per key.
    pub dedupe_key: Option<String>,
    pub run_at: Option<DateTime<Utc>>,
    pub max_attempts: i32,
}

impl NewJob {
    pub fn new(kind: &str, payload: Value) -> Self {
        Self {
            kind: kind.to_owned(),
            payload,
            project_id: None,
            requested_by: None,
            dedupe_key: None,
            run_at: None,
            max_attempts: 5,
        }
    }
}

/// The job [`enqueue`] returns: the new one, or the unfinished job already holding the dedupe key.
#[derive(Debug, Clone)]
pub struct Enqueued {
    pub job: Job,
    pub created: bool,
}

/// Adds a job; with a `dedupe_key` held by an unfinished job, returns that job instead.
pub async fn enqueue(pool: &PgPool, new: &NewJob) -> Result<Enqueued, sqlx::Error> {
    let inserted: Option<Job> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into jobs (id, kind, payload, project_id, requested_by, dedupe_key, run_at, max_attempts)
         values ($1, $2, $3, $4, $5, $6, coalesce($7, now()), $8)
         on conflict (dedupe_key) where status in ('queued', 'running') do nothing
         returning {COLUMNS}"
    )))
    .bind(Uuid::now_v7())
    .bind(&new.kind)
    .bind(Json(&new.payload))
    .bind(new.project_id)
    .bind(new.requested_by)
    .bind(&new.dedupe_key)
    .bind(new.run_at)
    .bind(new.max_attempts.max(1))
    .fetch_optional(pool)
    .await?;
    if let Some(job) = inserted {
        return Ok(Enqueued { job, created: true });
    }
    let existing: Job = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from jobs where dedupe_key = $1 and status in ('queued', 'running')"
    )))
    .bind(&new.dedupe_key)
    .fetch_one(pool)
    .await?;
    Ok(Enqueued {
        job: existing,
        created: false,
    })
}

/// One job by id.
pub async fn get(pool: &PgPool, id: Uuid) -> Result<Option<Job>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from jobs where id = $1"
    )))
    .bind(id)
    .fetch_optional(pool)
    .await
}

fn interval(d: Duration) -> f64 {
    d.as_secs_f64()
}

/// Fails expired final attempts and takes the oldest due job of these kinds with attempts remaining.
/// Both updates use `for update skip locked` to avoid waiting on another worker.
pub async fn claim(
    pool: &PgPool,
    kinds: &[String],
    lease: Duration,
) -> Result<Option<Job>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "with expired_final_attempts as (
            update jobs set status = 'failed', last_error = 'timeout', note = null,
                locked_until = null, finished_at = now(), updated_at = now()
            where id in (
                select id from jobs
                where kind = any($1) and status = 'running' and locked_until <= now()
                  and attempts >= max_attempts
                for update skip locked
            )
         )
         update jobs set status = 'running', attempts = attempts + 1,
                locked_until = now() + make_interval(secs => $2), updated_at = now()
         where id = (
             select id from jobs
             where kind = any($1) and attempts < max_attempts
               and ((status = 'queued' and run_at <= now()) or (status = 'running' and locked_until <= now()))
             order by run_at, id
             limit 1
             for update skip locked)
         returning {COLUMNS}"
    )))
    .bind(kinds)
    .bind(interval(lease))
    .fetch_optional(pool)
    .await
}

/// Finishes a claimed job. No-op when the claim was lost (the lease passed and another worker took the job).
pub async fn finish(pool: &PgPool, job: &Job, result: &Value) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update jobs set status = 'done', result = $3, note = null, locked_until = null, finished_at = now(),
                updated_at = now()
         where id = $1 and status = 'running' and attempts = $2",
    )
    .bind(job.id)
    .bind(job.attempts)
    .bind(Json(result))
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Saves private progress of a claimed job so subsequent polls can reuse already received data.
pub async fn checkpoint(pool: &PgPool, job: &Job, progress: &Value) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update jobs set result = $3, updated_at = now()
         where id = $1 and status = 'running' and attempts = $2
           and locked_until is not distinct from $4",
    )
    .bind(job.id)
    .bind(job.attempts)
    .bind(Json(progress))
    .bind(job.locked_until)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Queues a claimed job again after `after` on purpose: the attempt is not a failure (`attempts` back to 0).
pub async fn again(
    pool: &PgPool,
    job: &Job,
    after: Duration,
    note: Option<&str>,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update jobs set status = 'queued', attempts = 0, run_at = now() + make_interval(secs => $3), note = $4,
                last_error = null, locked_until = null, updated_at = now()
         where id = $1 and status = 'running' and attempts = $2",
    )
    .bind(job.id)
    .bind(job.attempts)
    .bind(interval(after))
    .bind(note)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Records a failed attempt: queued again after `retry` while attempts remain, else failed for good.
pub async fn fail(
    pool: &PgPool,
    job: &Job,
    error: &str,
    retry: Option<Duration>,
) -> Result<bool, sqlx::Error> {
    let error: String = error.chars().take(500).collect();
    let retry = retry.filter(|_| job.attempts < job.max_attempts);
    Ok(sqlx::query(
        "update jobs set last_error = $3, locked_until = null, updated_at = now(),
                status = case when $4::float8 is null then 'failed' else 'queued' end,
                run_at = case when $4::float8 is null then run_at else now() + make_interval(secs => $4) end,
                finished_at = case when $4::float8 is null then now() else null end
         where id = $1 and status = 'running' and attempts = $2",
    )
    .bind(job.id)
    .bind(job.attempts)
    .bind(error)
    .bind(retry.map(interval))
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Deletes finished (done or failed) jobs older than `age`.
pub async fn delete_finished(pool: &PgPool, age: Duration) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query(
        "delete from jobs where status in ('done', 'failed')
           and coalesce(finished_at, updated_at) < now() - make_interval(secs => $1)",
    )
    .bind(interval(age))
    .execute(pool)
    .await?
    .rows_affected())
}

/// The delay before retry `attempt` (1-based): 30 s doubling, at most an hour.
pub fn backoff(attempt: i32) -> Duration {
    let exp = u32::try_from(attempt.clamp(1, 16) - 1).unwrap_or(0);
    Duration::from_secs((30u64 << exp).min(3600))
}

/// What a run achieved.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Finished; the result is kept on the row.
    Done(Value),
    /// Run again after this delay (not a failure); `note` says why (e.g. `report_pending`).
    Again {
        after: Duration,
        note: Option<String>,
    },
}

/// Why a run failed. Codes only: no tokens or provider bodies.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum JobError {
    /// A passing failure: retried after `after` (default [`backoff`]) while attempts remain.
    #[error("retry: {code}")]
    Retry {
        code: String,
        after: Option<Duration>,
    },
    /// Retrying cannot help.
    #[error("fatal: {code}")]
    Fatal { code: String },
}

impl JobError {
    pub fn retry(code: impl Into<String>) -> Self {
        Self::Retry {
            code: code.into(),
            after: None,
        }
    }
    pub fn fatal(code: impl Into<String>) -> Self {
        Self::Fatal { code: code.into() }
    }
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Runs the jobs of one kind.
pub trait Handler: Send + Sync + 'static {
    fn kind(&self) -> &'static str;
    fn run<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, Result<Outcome, JobError>>;
}

#[derive(Debug, Clone)]
pub struct WorkerConfig {
    /// How often an idle loop looks for due jobs.
    pub poll: Duration,
    /// How long a claim lasts; a run longer than this is cut off and retried.
    pub lease: Duration,
    /// Parallel loops.
    pub concurrency: usize,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            poll: Duration::from_secs(2),
            lease: Duration::from_secs(300),
            concurrency: 2,
        }
    }
}

/// Claims and runs due jobs of the registered kinds.
#[derive(Clone)]
pub struct Worker {
    pool: PgPool,
    config: WorkerConfig,
    handlers: Arc<HashMap<&'static str, Arc<dyn Handler>>>,
}

impl Worker {
    pub fn new(pool: PgPool, config: WorkerConfig, handlers: Vec<Arc<dyn Handler>>) -> Self {
        Self {
            pool,
            config,
            handlers: Arc::new(handlers.into_iter().map(|h| (h.kind(), h)).collect()),
        }
    }

    fn kinds(&self) -> Vec<String> {
        self.handlers.keys().map(|k| (*k).to_owned()).collect()
    }

    /// Claims one due job and runs it to its outcome; `None` when nothing is due.
    pub async fn run_one(&self) -> Result<Option<Uuid>, sqlx::Error> {
        let Some(job) = claim(&self.pool, &self.kinds(), self.config.lease).await? else {
            return Ok(None);
        };
        let Some(handler) = self.handlers.get(job.kind.as_str()).cloned() else {
            fail(&self.pool, &job, "unknown_kind", None).await?;
            return Ok(Some(job.id));
        };
        let lease = self.config.lease;
        let task_job = job.clone();
        // A separate task: a panic in a handler fails the attempt instead of the loop.
        let run = tokio::spawn(async move {
            tokio::time::timeout(lease, handler.run(&task_job))
                .await
                .unwrap_or_else(|_| Err(JobError::retry("timeout")))
        });
        let outcome = run.await.unwrap_or_else(|_| Err(JobError::retry("panic")));
        match outcome {
            Ok(Outcome::Done(result)) => {
                finish(&self.pool, &job, &result).await?;
            }
            Ok(Outcome::Again { after, note }) => {
                again(&self.pool, &job, after, note.as_deref()).await?;
            }
            Err(JobError::Retry { code, after }) => {
                tracing::info!(kind = %job.kind, job = %job.id, attempt = job.attempts, code = %code, "job retry");
                let delay = after.unwrap_or_else(|| backoff(job.attempts));
                fail(&self.pool, &job, &code, Some(delay)).await?;
            }
            Err(JobError::Fatal { code }) => {
                tracing::info!(kind = %job.kind, job = %job.id, code = %code, "job failed");
                fail(&self.pool, &job, &code, None).await?;
            }
        }
        Ok(Some(job.id))
    }

    /// Runs every job that is due now (tests and one-off runs).
    pub async fn run_due(&self) -> Result<usize, sqlx::Error> {
        let mut n = 0;
        while self.run_one().await?.is_some() {
            n += 1;
        }
        Ok(n)
    }

    /// `concurrency` loops until `shutdown` turns true; each finishes the job in hand before it stops.
    pub async fn run(self, shutdown: watch::Receiver<bool>) {
        let loops: Vec<_> = (0..self.config.concurrency.max(1))
            .map(|_| {
                let (worker, mut stop) = (self.clone(), shutdown.clone());
                tokio::spawn(async move {
                    loop {
                        if *stop.borrow() {
                            break;
                        }
                        match worker.run_one().await {
                            Ok(Some(_)) => continue,
                            Ok(None) => {}
                            Err(e) => tracing::warn!(error = %e, "job queue unavailable"),
                        }
                        tokio::select! {
                            _ = tokio::time::sleep(worker.config.poll) => {}
                            _ = stop.changed() => {}
                        }
                    }
                })
            })
            .collect();
        for l in loops {
            let _ = l.await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tech_background_jobs_backoff_doubles_to_an_hour() {
        assert_eq!(backoff(1), Duration::from_secs(30));
        assert_eq!(backoff(2), Duration::from_secs(60));
        assert_eq!(backoff(4), Duration::from_secs(240));
        assert_eq!(backoff(8), Duration::from_secs(3600));
        assert_eq!(backoff(40), Duration::from_secs(3600));
        assert_eq!(backoff(0), Duration::from_secs(30));
    }
}
