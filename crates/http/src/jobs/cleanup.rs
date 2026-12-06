//! The hourly cleanup (was a `tokio::interval` in `guru-api serve`): expired sessions, expired OAuth states and
//! finished jobs older than 30 days. One recurring job: each run queues itself again an hour later.

use std::time::Duration;

use guru_jobs::{BoxFuture, Handler, Job, JobError, Outcome};

pub const KIND: &str = "cleanup";
pub const EVERY: Duration = Duration::from_secs(3600);
/// Finished jobs are kept this long (the passport reads the newest import job).
pub const KEEP_FINISHED: Duration = Duration::from_secs(30 * 86400);

pub struct Cleanup {
    pub pool: sqlx::PgPool,
}

impl Handler for Cleanup {
    fn kind(&self) -> &'static str {
        KIND
    }

    fn run<'a>(&'a self, _job: &'a Job) -> BoxFuture<'a, Result<Outcome, JobError>> {
        Box::pin(async move {
            let db = |_| JobError::retry("database");
            let sessions = guru_db::sessions::delete_expired(&self.pool)
                .await
                .map_err(db)?;
            let states = guru_db::oauth_accounts::delete_expired_states(&self.pool)
                .await
                .map_err(db)?;
            let jobs = guru_jobs::delete_finished(&self.pool, KEEP_FINISHED)
                .await
                .map_err(db)?;
            if sessions + states + jobs > 0 {
                tracing::info!(sessions, states, jobs, "cleanup removed expired rows");
            }
            Ok(Outcome::Again {
                after: EVERY,
                note: None,
            })
        })
    }
}
