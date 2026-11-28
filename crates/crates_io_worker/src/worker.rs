use crate::job_registry::JobRegistry;
use crate::storage;
use crate::util::try_to_extract_panic_info;
use anyhow::anyhow;
use diesel::prelude::*;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncConnection, AsyncPgConnection};
use futures_util::FutureExt;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Notify;
use tokio::time::sleep;
use tokio_util::sync::CancellationToken;
use tracing::{Instrument, debug, error, info, info_span, warn};

pub struct Worker<Context> {
    pub(crate) name: String,
    pub(crate) connection_pool: Pool<AsyncPgConnection>,
    pub(crate) context: Context,
    pub(crate) job_registry: Arc<JobRegistry<Context>>,
    pub(crate) shutdown_when_queue_empty: bool,
    pub(crate) poll_interval: Duration,
    /// Signaled by the [`listener`](crate::listener) when a new job is enqueued.
    pub(crate) notify: Arc<Notify>,
    /// Cancelled when the runner shuts down, after which no new jobs are claimed.
    pub(crate) shutdown: CancellationToken,
}

impl<Context: Clone + Send + Sync + 'static> Worker<Context> {
    /// Run background jobs until the runner shuts down, or until the queue is
    /// empty if `shutdown_when_queue_empty` is set.
    pub async fn run(&self) {
        while !self.shutdown.is_cancelled() {
            // Register interest in notifications *before* querying the database,
            // so that a notification arriving while we run or look up a job is
            // not missed.
            let mut notified = std::pin::pin!(self.notify.notified());
            notified.as_mut().enable();

            match self.run_next_job().await {
                // A job was run, so immediately look for the next one.
                Ok(Some(_)) => continue,
                Ok(None) if self.shutdown_when_queue_empty => {
                    debug!("No pending background worker jobs found. Shutting down the worker…");
                    break;
                }
                Ok(None) => {
                    debug!(
                        "No pending background worker jobs found. Waiting for a notification, or polling again in {:?}…",
                        self.poll_interval
                    );
                    // Wake up as soon as a new job is enqueued, but keep polling
                    // as a fallback so that retriable jobs are eventually picked
                    // up even without a notification.
                    tokio::select! {
                        _ = notified => {}
                        _ = sleep(self.poll_interval) => {}
                        _ = self.shutdown.cancelled() => {}
                    }
                }
                Err(error) => {
                    error!("Failed to run job: {error:#}");
                    tokio::select! {
                        _ = sleep(self.poll_interval) => {}
                        _ = self.shutdown.cancelled() => {}
                    }
                }
            }
        }
    }

    /// Run the next job in the queue, if there is one.
    ///
    /// Returns:
    /// - `Ok(Some(job_id))` if a job was run
    /// - `Ok(None)` if no jobs were waiting or the runner is shutting down
    /// - `Err(...)` if there was an error retrieving the job
    async fn run_next_job(&self) -> anyhow::Result<Option<i64>> {
        let context = self.context.clone();
        let job_registry = self.job_registry.clone();
        let mut conn = self.connection_pool.get().await?;

        let job_types = job_registry.job_types();
        conn.transaction(async |conn| {
            debug!("Looking for next background worker job…");
            let Some(job) = storage::find_next_unlocked_job(conn, &job_types)
                .await
                .optional()?
            else {
                return Ok(None);
            };

            // The shutdown may have started while the job was looked up.
            // Returning here releases the lock without running the job.
            if self.shutdown.is_cancelled() {
                return Ok(None);
            }

            let job_id = job.id;
            let job_type = job.job_type;

            let span = info_span!(
                parent: None,
                "worker.job",
                otel.name = %job_type,
                otel.kind = "consumer",
                worker.name = %self.name,
                job.id = %job_id,
                job.typ = %job_type,
                job.outcome = tracing::field::Empty,
                otel.status_code = tracing::field::Empty,
                otel.status_description = tracing::field::Empty,
            );
            info!(parent: &span, "Background job {job_type} ({job_id}) started");

            let future = async {
                let run_task_fn = job_registry
                    .get(&job_type)
                    .ok_or_else(|| anyhow!("Unknown job type {}", job_type))?;

                AssertUnwindSafe(run_task_fn(context, job.data))
                    .catch_unwind()
                    .await
                    .map_err(|e| try_to_extract_panic_info(&e))
                    .flatten()
            };

            let start = Instant::now();
            let result = future.instrument(span.clone()).await;
            let duration = start.elapsed();

            async {
                match result {
                    Ok(_) => {
                        span.record("job.outcome", "success");
                        info!(
                            job.outcome = "success",
                            duration = duration.as_nanos(),
                            "Background job {job_type} ({job_id}) completed",
                        );
                        storage::delete_successful_job(conn, job_id).await?
                    }
                    Err(error) => {
                        span.record("job.outcome", "failure");
                        span.record("otel.status_code", "ERROR");
                        span.record("otel.status_description", format_args!("{error:#}"));
                        warn!(
                            job.outcome = "failure",
                            duration = duration.as_nanos(),
                            "Background job {job_type} ({job_id}) failed: {error:#}",
                        );
                        storage::update_failed_job(conn, job_id).await;
                    }
                }

                Ok(Some(job_id))
            }
            .instrument(span.clone())
            .await
        })
        .await
    }
}
