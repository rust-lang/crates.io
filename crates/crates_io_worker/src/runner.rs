use crate::background_job::DEFAULT_QUEUE;
use crate::job_registry::JobRegistry;
use crate::worker::Worker;
use crate::{BackgroundJob, listener, storage};
use anyhow::anyhow;
use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::deadpool::Pool;
use futures_util::FutureExt;
use std::collections::HashMap;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Notify;
use tokio::task::{JoinError, JoinHandle, JoinSet};
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;
use tracing::{Instrument, error, info, info_span, warn};

const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(1);

/// The core runner responsible for locking and running jobs
pub struct Runner<Context> {
    connection_pool: Pool<AsyncPgConnection>,
    queues: HashMap<String, Queue<Context>>,
    context: Context,
    shutdown_when_queue_empty: bool,
}

impl<Context: Clone + Send + Sync + 'static> Runner<Context> {
    pub fn new(connection_pool: Pool<AsyncPgConnection>, context: Context) -> Self {
        Self {
            connection_pool,
            queues: HashMap::new(),
            context,
            shutdown_when_queue_empty: false,
        }
    }

    /// Registers a new job type for this job runner.
    pub fn register_job_type<J: BackgroundJob<Context = Context>>(mut self) -> Self {
        let queue = self.queues.entry(J::QUEUE.into()).or_default();
        queue.job_registry.register::<J>();
        self
    }

    /// Adjusts the configuration of the [`DEFAULT_QUEUE`] queue.
    pub fn configure_default_queue<F>(self, f: F) -> Self
    where
        F: FnOnce(&mut Queue<Context>) -> &Queue<Context>,
    {
        self.configure_queue(DEFAULT_QUEUE, f)
    }

    /// Adjusts the configuration of a queue. If the queue does not exist,
    /// it will be created.
    pub fn configure_queue<F>(mut self, name: &str, f: F) -> Self
    where
        F: FnOnce(&mut Queue<Context>) -> &Queue<Context>,
    {
        f(self.queues.entry(name.into()).or_default());
        self
    }

    /// Sets the runner to shut down when the background job queue is empty.
    pub fn shutdown_when_queue_empty(mut self) -> Self {
        self.shutdown_when_queue_empty = true;
        self
    }

    /// Starts the background workers.
    ///
    /// This returns a `RunHandle` which can be used to wait for the workers to shutdown.
    pub fn start(&self) -> RunHandle {
        // Workers wait on this to be woken up when a new job is enqueued.
        let notify = Arc::new(Notify::new());
        let shutdown = CancellationToken::new();

        // Listen for `NOTIFY` messages and wake up the workers. This is skipped
        // when shutting down on an empty queue (e.g. in tests), where workers
        // simply poll until the queue drains.
        let listener = (!self.shutdown_when_queue_empty).then(|| {
            let pool = self.connection_pool.clone();
            let notify = notify.clone();
            tokio::spawn(async move {
                // `listen_for_new_jobs()` loops forever, so it should never
                // return. Catch a panic (or an unexpected return) and log it,
                // since the workers otherwise silently fall back to polling.
                if AssertUnwindSafe(listener::listen_for_new_jobs(pool, notify))
                    .catch_unwind()
                    .await
                    .is_err()
                {
                    error!("Background job listener panicked");
                } else {
                    warn!("Background job listener stopped unexpectedly");
                }
            })
        });

        let mut workers = JoinSet::new();
        for (queue_name, queue) in &self.queues {
            for i in 1..=queue.num_workers {
                let name = format!("background-worker-{queue_name}-{i}");
                info!(worker.name = %name, "Starting worker…");

                let worker = Worker {
                    name: name.clone(),
                    connection_pool: self.connection_pool.clone(),
                    context: self.context.clone(),
                    job_registry: Arc::new(queue.job_registry.clone()),
                    shutdown_when_queue_empty: self.shutdown_when_queue_empty,
                    poll_interval: queue.poll_interval,
                    notify: notify.clone(),
                    shutdown: shutdown.clone(),
                };

                let span = info_span!("worker", worker.name = %name);
                workers.spawn(async move { worker.run().instrument(span).await });
            }
        }

        RunHandle {
            workers,
            listener,
            shutdown,
        }
    }

    /// Checks if any jobs in the queue have failed.
    ///
    /// This function is intended for use in tests and will return an error if
    /// any jobs have failed.
    pub async fn check_for_failed_jobs(&self) -> anyhow::Result<()> {
        let mut conn = self.connection_pool.get().await?;

        let failed_jobs = storage::failed_job_count(&mut conn).await?;
        if failed_jobs == 0 {
            Ok(())
        } else {
            Err(anyhow!("{failed_jobs} jobs failed"))
        }
    }
}

pub struct RunHandle {
    workers: JoinSet<()>,
    listener: Option<JoinHandle<()>>,
    shutdown: CancellationToken,
}

impl RunHandle {
    /// Waits for all background workers to shut down.
    pub async fn wait_for_shutdown(&mut self) {
        while let Some(result) = self.workers.join_next().await {
            log_panic(result);
        }
    }

    /// Stops the background workers from claiming new jobs and waits up to
    /// `grace_period` for running jobs to finish.
    ///
    /// Jobs still running after the grace period are aborted, which does not
    /// stop work running in `spawn_blocking()`. The connections of aborted
    /// jobs return to the pool with their transactions still open and keep
    /// the jobs locked until the pool discards them on the next checkout or
    /// the process exits. The transactions then roll back, so the jobs are
    /// retried later without counting as failures.
    pub async fn shutdown(mut self, grace_period: Duration) {
        info!("Shutting down background workers…");
        self.shutdown.cancel();
        if let Some(listener) = &self.listener {
            listener.abort();
        }

        if timeout(grace_period, self.wait_for_shutdown())
            .await
            .is_err()
        {
            let num_running = self.workers.len();
            warn!(
                "{num_running} background jobs did not finish within {grace_period:?}, aborting them…"
            );
            self.workers.abort_all();
            self.wait_for_shutdown().await;
        }
    }
}

impl Drop for RunHandle {
    /// Leaves the workers running, like dropping a `JoinHandle` would.
    fn drop(&mut self) {
        self.workers.detach_all();
    }
}

/// Logs a worker task panic. Cancellations from aborted tasks are expected
/// during shutdown and are not logged.
fn log_panic(result: Result<(), JoinError>) {
    if let Err(error) = result
        && error.is_panic()
    {
        warn!("Background worker task panicked: {error}");
    }
}

pub struct Queue<Context> {
    job_registry: JobRegistry<Context>,
    num_workers: usize,
    poll_interval: Duration,
}

impl<Context> Default for Queue<Context> {
    fn default() -> Self {
        Self {
            job_registry: JobRegistry::default(),
            num_workers: 1,
            poll_interval: DEFAULT_POLL_INTERVAL,
        }
    }
}

impl<Context> Queue<Context> {
    /// Sets the number of workers to spawn for this queue.
    ///
    /// Setting this to zero disables the queue.
    pub fn num_workers(&mut self, num_workers: usize) -> &mut Self {
        self.num_workers = num_workers;
        self
    }

    /// Sets the interval after which each worker of this queue polls for new jobs.
    pub fn poll_interval(&mut self, poll_interval: Duration) -> &mut Self {
        self.poll_interval = poll_interval;
        self
    }
}
